use jarvis_core::APP_CONFIG_DIR;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Path, PathBuf};

/// Port must match `IPC_PORT` in jarvis-core/ipc/server.rs.
const JARVIS_APP_IPC_PORT: u16 = 9712;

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

    if response.status() == reqwest::StatusCode::NOT_FOUND {
        log::warn!("Marketplace registry not found at {REGISTRY_URL} (HTTP 404) — registry not yet deployed");
        return Err("registry_unavailable".to_string());
    }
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
/// Steps: download ZIP → verify SHA-256 → extract → validate plugin.json id matches registry id.
#[tauri::command]
pub async fn install_plugin(entry: RegistryEntry) -> Result<String, String> {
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

    // verify SHA-256 (skip if checksum is all zeros — development placeholder)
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

    let base_dir = APP_CONFIG_DIR
        .get()
        .ok_or("APP_CONFIG_DIR not initialized")?;

    extract_and_validate_zip(bytes.as_ref(), &entry.id, base_dir)?;

    // Extra check: plugin.json id must match registry id
    let manifest_path = base_dir.join("plugins").join(&entry.id).join("plugin.json");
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

    notify_plugin_installed(&entry.id).await;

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

/// Remove an installed plugin by ID.
#[tauri::command]
pub fn uninstall_plugin(id: String) -> Result<String, String> {
    let base_dir = APP_CONFIG_DIR
        .get()
        .ok_or("APP_CONFIG_DIR not initialized")?;
    let plugin_dir = base_dir.join("plugins").join(&id);
    if !plugin_dir.exists() {
        return Err(format!("Plugin '{}' is not installed", id));
    }
    std::fs::remove_dir_all(&plugin_dir)
        .map_err(|e| format!("Failed to remove plugin '{}': {e}", id))?;
    Ok(format!("Plugin '{}' removed", id))
}

/// Install a plugin from a local ZIP file path.
#[tauri::command]
pub async fn install_plugin_from_zip(path: String) -> Result<String, String> {
    let bytes = std::fs::read(&path).map_err(|e| format!("Failed to read ZIP file: {e}"))?;
    let base_dir = APP_CONFIG_DIR
        .get()
        .ok_or("APP_CONFIG_DIR not initialized")?;

    // peek plugin.json to get id before extracting
    let cursor = std::io::Cursor::new(bytes.as_slice());
    let mut archive = zip::ZipArchive::new(cursor).map_err(|e| format!("Invalid ZIP: {e}"))?;
    let id = read_plugin_id_from_archive(&mut archive)?;

    extract_and_validate_zip(&bytes, &id, base_dir)?;
    notify_plugin_installed(&id).await;

    Ok(format!("Plugin '{}' installed from local ZIP", id))
}

/// Install a plugin by downloading a ZIP from a URL.
/// If `checksum_sha256` is provided, the download is verified before extraction.
/// If absent, install proceeds with a WARN in the log.
#[tauri::command]
pub async fn install_plugin_from_url(
    url: String,
    plugin_id: String,
    checksum_sha256: Option<String>,
) -> Result<String, String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let bytes = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {e}"))?
        .bytes()
        .await
        .map_err(|e| format!("Read failed: {e}"))?;

    match &checksum_sha256 {
        Some(expected) => {
            let mut hasher = Sha256::new();
            hasher.update(&bytes);
            let actual = hex::encode(hasher.finalize());
            if actual != *expected {
                return Err(format!(
                    "Checksum mismatch: expected {expected}, got {actual}"
                ));
            }
        }
        None => {
            log::warn!(
                "install_plugin_from_url: no checksum provided for '{}' — installing without verification",
                plugin_id
            );
        }
    }

    let base_dir = APP_CONFIG_DIR
        .get()
        .ok_or("APP_CONFIG_DIR not initialized")?;
    extract_and_validate_zip(bytes.as_ref(), &plugin_id, base_dir)?;
    notify_plugin_installed(&plugin_id).await;

    Ok(format!("Plugin '{}' installed from URL", plugin_id))
}

// ── Private helpers ───────────────────────────────────────────────────────────

/// Extract a ZIP archive to `base_dir/plugins/<plugin_id>/` and verify plugin.json is valid.
fn extract_and_validate_zip(bytes: &[u8], plugin_id: &str, base_dir: &Path) -> Result<(), String> {
    let plugin_dir: PathBuf = base_dir.join("plugins").join(plugin_id);
    std::fs::create_dir_all(&plugin_dir)
        .map_err(|e| format!("Failed to create plugin dir: {e}"))?;

    let cursor = std::io::Cursor::new(bytes);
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

    // validate plugin.json exists and has an id field
    let manifest_path = plugin_dir.join("plugin.json");
    if !manifest_path.exists() {
        return Err("Installed ZIP does not contain plugin.json".to_string());
    }
    let manifest_raw = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("Failed to read plugin.json: {e}"))?;
    let manifest: serde_json::Value =
        serde_json::from_str(&manifest_raw).map_err(|e| format!("Invalid plugin.json: {e}"))?;
    if manifest.get("id").and_then(|v| v.as_str()).is_none() {
        return Err("plugin.json missing 'id' field".to_string());
    }

    Ok(())
}

/// Notify jarvis-app that a plugin was installed by sending `IpcAction::PluginInstalled`
/// via WebSocket. Fire-and-forget: non-fatal if jarvis-app is not running.
async fn notify_plugin_installed(id: &str) {
    use futures_util::SinkExt;
    use tokio_tungstenite::tungstenite::Message;

    let url = format!("ws://127.0.0.1:{}/", JARVIS_APP_IPC_PORT);
    match tokio_tungstenite::connect_async(&url).await {
        Ok((mut ws, _)) => {
            let msg = serde_json::json!({ "action": "plugin_installed", "id": id });
            if let Err(e) = ws.send(Message::Text(msg.to_string().into())).await {
                log::warn!("notify_plugin_installed: failed to send WS message: {}", e);
            }
        }
        Err(e) => {
            log::warn!(
                "notify_plugin_installed: could not connect to jarvis-app (it may not be running): {}",
                e
            );
        }
    }
}

/// Read the plugin ID from an open ZIP archive without fully extracting it.
fn read_plugin_id_from_archive<R: std::io::Read + std::io::Seek>(
    archive: &mut zip::ZipArchive<R>,
) -> Result<String, String> {
    let mut file = archive
        .by_name("plugin.json")
        .map_err(|_| "ZIP does not contain plugin.json".to_string())?;
    let mut content = String::new();
    file.read_to_string(&mut content)
        .map_err(|e| format!("Failed to read plugin.json from ZIP: {e}"))?;
    let manifest: serde_json::Value =
        serde_json::from_str(&content).map_err(|e| format!("Invalid plugin.json: {e}"))?;
    manifest
        .get("id")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "plugin.json missing 'id' field".to_string())
}
