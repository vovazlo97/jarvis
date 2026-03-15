use jarvis_core::APP_CONFIG_DIR;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::PathBuf;

const REGISTRY_URL: &str =
    "https://raw.githubusercontent.com/vovazlo97/jarvis-marketplace/main/registry.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegistryEntry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub trust_level: String,
    pub download_url: String,
    pub checksum_sha256: String,
    pub tags: Vec<String>,
    pub min_jarvis_version: String,
    pub homepage: Option<String>,
    pub published_at: String,
}

#[derive(Debug, Deserialize)]
struct Registry {
    schema_version: String,
    plugins: Vec<RegistryEntry>,
}

/// Fetch the marketplace registry from GitHub.
/// Returns list of plugin entries on success.
#[tauri::command]
pub async fn fetch_marketplace() -> Result<Vec<RegistryEntry>, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("Failed to build HTTP client: {e}"))?;

    let response = client
        .get(REGISTRY_URL)
        .send()
        .await
        .map_err(|e| format!("Failed to fetch registry: {e}"))?;

    if !response.status().is_success() {
        return Err(format!("Registry returned HTTP {}", response.status()));
    }

    let registry: Registry = response
        .json()
        .await
        .map_err(|e| format!("Failed to parse registry JSON: {e}"))?;

    if registry.schema_version != "1" {
        return Err(format!(
            "Unsupported registry schema version: {}",
            registry.schema_version
        ));
    }

    Ok(registry.plugins)
}

/// Download and install a plugin from a registry entry.
/// Steps: download ZIP → verify SHA-256 → extract to APP_CONFIG_DIR/plugins/<id>/ → validate plugin.json
#[tauri::command]
pub async fn install_plugin(entry: RegistryEntry) -> Result<String, String> {
    // 1. download ZIP into memory
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let bytes = client
        .get(&entry.download_url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?
        .bytes()
        .await
        .map_err(|e| format!("Failed to read download: {e}"))?;

    // 2. verify SHA-256 (skip if checksum is all zeros — development placeholder)
    let expected = &entry.checksum_sha256;
    let is_placeholder = expected.chars().all(|c| c == '0');
    if !is_placeholder {
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let actual = hex::encode(hasher.finalize());
        if actual != *expected {
            return Err(format!(
                "Checksum mismatch: expected {expected}, got {actual}"
            ));
        }
    }

    // 3. extract ZIP to APP_CONFIG_DIR/plugins/<id>/
    let base_dir = APP_CONFIG_DIR
        .get()
        .ok_or("APP_CONFIG_DIR not initialized")?;
    let plugin_dir: PathBuf = base_dir.join("plugins").join(&entry.id);
    std::fs::create_dir_all(&plugin_dir)
        .map_err(|e| format!("Failed to create plugin dir: {e}"))?;

    let cursor = std::io::Cursor::new(bytes.as_ref());
    let mut archive =
        zip::ZipArchive::new(cursor).map_err(|e| format!("Failed to open ZIP: {e}"))?;

    for i in 0..archive.len() {
        let mut file = archive
            .by_index(i)
            .map_err(|e| format!("ZIP entry error: {e}"))?;

        // sanitize path — prevent zip-slip
        let raw_name = file.name().to_string();
        let safe_name = raw_name.trim_start_matches('/').trim_start_matches("..");
        if safe_name.contains("..") {
            return Err(format!("Unsafe path in ZIP: {raw_name}"));
        }

        let out_path = plugin_dir.join(safe_name);

        if file.is_dir() {
            std::fs::create_dir_all(&out_path)
                .map_err(|e| format!("Failed to create dir {out_path:?}: {e}"))?;
        } else {
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("Failed to create parent dir: {e}"))?;
            }
            let mut content = Vec::new();
            file.read_to_end(&mut content)
                .map_err(|e| format!("Failed to read ZIP entry: {e}"))?;
            std::fs::write(&out_path, &content)
                .map_err(|e| format!("Failed to write {out_path:?}: {e}"))?;
        }
    }

    // 4. validate plugin.json exists and is valid JSON with required `id` field
    let manifest_path = plugin_dir.join("plugin.json");
    if !manifest_path.exists() {
        return Err("Installed ZIP does not contain plugin.json".to_string());
    }

    let manifest_raw = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("Failed to read plugin.json: {e}"))?;
    let manifest: serde_json::Value =
        serde_json::from_str(&manifest_raw).map_err(|e| format!("Invalid plugin.json: {e}"))?;

    let manifest_id = manifest
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or("plugin.json missing 'id' field")?;

    if manifest_id != entry.id {
        return Err(format!(
            "plugin.json id '{}' does not match registry id '{}'",
            manifest_id, entry.id
        ));
    }

    Ok(format!("Plugin '{}' installed successfully", entry.id))
}

/// List installed plugins (dirs in APP_CONFIG_DIR/plugins/ that have plugin.json).
#[tauri::command]
pub fn list_installed_plugins() -> Vec<String> {
    let base_dir = match APP_CONFIG_DIR.get() {
        Some(d) => d,
        None => return vec![],
    };
    let plugins_dir = base_dir.join("plugins");
    if !plugins_dir.exists() {
        return vec![];
    }
    std::fs::read_dir(&plugins_dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            if path.is_dir() && path.join("plugin.json").exists() {
                path.file_name()?.to_str().map(|s| s.to_string())
            } else {
                None
            }
        })
        .collect()
}
