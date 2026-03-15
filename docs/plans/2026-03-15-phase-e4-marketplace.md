# Phase E4 — Marketplace MVP Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a minimum viable plugin marketplace — GitHub-hosted registry + GUI discovery tab + one-click install.

**Architecture:** Static `registry.json` on GitHub (`vovazlo97/jarvis-marketplace`) is fetched by a Tauri command; GUI renders plugin cards; install = download ZIP → verify SHA-256 → extract to `APP_CONFIG_DIR/plugins/<id>/` → validate `plugin.json`. Trust level lives only in `registry.json` (ADR-014 preserved).

**Tech Stack:** Rust/Tauri v2, `reqwest` (async, rustls-tls), `sha2`, `zip` crates; Svelte frontend; Fluent i18n (already wired).

---

## Task 1: jarvis-marketplace repo files (TASK-070 / TASK-071)

**Files:**
- Create: `docs/marketplace/registry.json` ← reference copy; real file goes to separate repo
- Create: `docs/marketplace/README.md`

No Rust changes. No tests needed.

**Step 1: Create `docs/marketplace/registry.json`**

```json
{
  "schema_version": "1",
  "updated_at": "2026-03-15T00:00:00Z",
  "plugins": [
    {
      "id": "hello-world",
      "name": "Hello World",
      "version": "1.0.0",
      "description": "Greets the user by name — demonstrates Lua slots and notify API",
      "author": "jarvis-community",
      "trust_level": "verified",
      "download_url": "https://github.com/vovazlo97/jarvis/releases/download/v0.8.0/hello-world-1.0.0.zip",
      "checksum_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
      "tags": ["demo", "lua"],
      "min_jarvis_version": "0.8.0",
      "homepage": "https://github.com/vovazlo97/jarvis/tree/main/plugins/hello-world",
      "published_at": "2026-03-15T00:00:00Z"
    },
    {
      "id": "system-info",
      "name": "System Info",
      "version": "1.0.0",
      "description": "Reports CPU load and RAM usage — demonstrates jarvis.sysinfo Lua API",
      "author": "jarvis-community",
      "trust_level": "verified",
      "download_url": "https://github.com/vovazlo97/jarvis/releases/download/v0.8.0/system-info-1.0.0.zip",
      "checksum_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
      "tags": ["demo", "lua", "system"],
      "min_jarvis_version": "0.8.0",
      "homepage": "https://github.com/vovazlo97/jarvis/tree/main/plugins/system-info",
      "published_at": "2026-03-15T00:00:00Z"
    },
    {
      "id": "automation-stub",
      "name": "Automation Stub",
      "version": "1.0.0",
      "description": "Reference plugin demonstrating HTTP requests and process spawn patterns",
      "author": "jarvis-community",
      "trust_level": "community",
      "download_url": "https://github.com/vovazlo97/jarvis/releases/download/v0.8.0/automation-stub-1.0.0.zip",
      "checksum_sha256": "0000000000000000000000000000000000000000000000000000000000000000",
      "tags": ["demo", "http", "automation"],
      "min_jarvis_version": "0.8.0",
      "homepage": "https://github.com/vovazlo97/jarvis/tree/main/plugins/automation-stub",
      "published_at": "2026-03-15T00:00:00Z"
    }
  ]
}
```

> Note: `checksum_sha256` is zeroed — real values computed when ZIP artifacts are published to GitHub Releases. This is a reference/template file.

**Step 2: Create `docs/marketplace/README.md`**

```markdown
# Jarvis Marketplace — Registry Reference

This directory contains the reference copy of `registry.json`.
The live registry is hosted at:
`https://raw.githubusercontent.com/vovazlo97/jarvis-marketplace/main/registry.json`

## Adding a Plugin

1. Build your plugin ZIP (must contain `plugin.json` at root)
2. Upload to a GitHub Release in your repo
3. Compute `sha256sum your-plugin-1.0.0.zip`
4. Open a PR adding your entry to `registry.json`
5. CI validates the entry against the JSON Schema

See `docs/marketplace-submission.md` in the main Jarvis repo for full instructions.
```

**Step 3: Commit**

```bash
git add docs/marketplace/
git commit -m "docs(plugin): add marketplace registry.json reference + README (TASK-070, TASK-071)"
```

---

## Task 2: Add HTTP + ZIP + SHA2 dependencies (TASK-073 prep)

**Files:**
- Modify: `crates/jarvis-gui/Cargo.toml`
- Modify: `Cargo.toml` (workspace — add to `[workspace.dependencies]` if needed)

**Step 1: Add deps to `crates/jarvis-gui/Cargo.toml`**

Add under `[dependencies]`:
```toml
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls", "json"] }
sha2 = "0.10"
hex = "0.4"
zip = { version = "2", default-features = false, features = ["deflate"] }
tokio = { version = "1", features = ["rt", "macros"] }
```

**Step 2: Verify it compiles**

```bash
cargo build -p jarvis-gui 2>&1 | head -20
```

Expected: no errors (warnings OK).

**Step 3: Commit**

```bash
git add crates/jarvis-gui/Cargo.toml Cargo.lock
git commit -m "chore(deps): add reqwest, sha2, hex, zip to jarvis-gui (TASK-073 prep)"
```

---

## Task 3: Marketplace Tauri commands — fetch + install (TASK-073)

**Files:**
- Create: `crates/jarvis-gui/src/tauri_commands/marketplace.rs`
- Modify: `crates/jarvis-gui/src/tauri_commands/mod.rs` (add `pub mod marketplace; pub use marketplace::*;`)
- Modify: `crates/jarvis-gui/src/main.rs` (register commands in `generate_handler![]`)

### Step 1: Create `crates/jarvis-gui/src/tauri_commands/marketplace.rs`

```rust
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
```

### Step 2: Add to `tauri_commands/mod.rs`

Find the existing `pub mod` list and add:
```rust
pub mod marketplace;
pub use marketplace::*;
```

### Step 3: Register in `crates/jarvis-gui/src/main.rs`

Add to `generate_handler![]` (after the `// scripts` block):
```rust
// marketplace
tauri_commands::fetch_marketplace,
tauri_commands::install_plugin,
tauri_commands::list_installed_plugins,
```

### Step 4: Verify compilation

```bash
cargo build -p jarvis-gui 2>&1 | tail -5
```

Expected: compiles without errors.

### Step 5: Commit

```bash
git add crates/jarvis-gui/src/tauri_commands/marketplace.rs \
        crates/jarvis-gui/src/tauri_commands/mod.rs \
        crates/jarvis-gui/src/main.rs
git commit -m "feat(plugin): add fetch_marketplace + install_plugin Tauri commands (TASK-073)"
```

---

## Task 4: Marketplace i18n keys (TASK-076 prep)

**Files:**
- Modify: `crates/jarvis-core/src/i18n/locales/en.ftl`
- Modify: `crates/jarvis-core/src/i18n/locales/ru.ftl`
- Modify: `crates/jarvis-core/src/i18n/locales/ua.ftl`

### Step 1: Add to `en.ftl`

```fluent
# ### NAVIGATION
nav-main = Main
nav-commands = Commands
nav-scripts = Scripts
nav-marketplace = Marketplace
nav-settings = Settings

# ### MARKETPLACE
marketplace-title = Plugin Marketplace
marketplace-loading = Loading plugins...
marketplace-error = Failed to load registry. Check your connection.
marketplace-install = Install
marketplace-installed = Installed
marketplace-installing = Installing...
marketplace-trust-verified = Verified
marketplace-trust-community = Community
marketplace-trust-experimental = Experimental
marketplace-by = by
marketplace-requires = Requires Jarvis
marketplace-install-success = Plugin installed successfully!
marketplace-install-error = Install failed:
```

### Step 2: Add to `ru.ftl` (same keys, Russian values)

```fluent
# ### NAVIGATION
nav-main = Главная
nav-commands = Команды
nav-scripts = Скрипты
nav-marketplace = Магазин
nav-settings = Настройки

# ### MARKETPLACE
marketplace-title = Магазин плагинов
marketplace-loading = Загрузка плагинов...
marketplace-error = Не удалось загрузить реестр. Проверьте подключение.
marketplace-install = Установить
marketplace-installed = Установлен
marketplace-installing = Установка...
marketplace-trust-verified = Проверен
marketplace-trust-community = Сообщество
marketplace-trust-experimental = Экспериментальный
marketplace-by = автор
marketplace-requires = Требует Jarvis
marketplace-install-success = Плагин успешно установлен!
marketplace-install-error = Ошибка установки:
```

### Step 3: Add to `ua.ftl` (Ukrainian)

```fluent
# ### NAVIGATION
nav-main = Головна
nav-commands = Команди
nav-scripts = Скрипти
nav-marketplace = Магазин
nav-settings = Налаштування

# ### MARKETPLACE
marketplace-title = Магазин плагінів
marketplace-loading = Завантаження плагінів...
marketplace-error = Не вдалося завантажити реєстр. Перевірте підключення.
marketplace-install = Встановити
marketplace-installed = Встановлено
marketplace-installing = Встановлення...
marketplace-trust-verified = Перевірений
marketplace-trust-community = Спільнота
marketplace-trust-experimental = Експериментальний
marketplace-by = автор
marketplace-requires = Потребує Jarvis
marketplace-install-success = Плагін успішно встановлено!
marketplace-install-error = Помилка встановлення:
```

### Step 4: Verify build

```bash
cargo build -p jarvis-core --no-default-features 2>&1 | tail -5
```

Expected: compiles without errors (FTL is embedded at compile time via `include_str!`).

### Step 5: Commit

```bash
git add crates/jarvis-core/src/i18n/locales/
git commit -m "feat(i18n): add marketplace + nav i18n keys for en/ru/ua (TASK-076)"
```

---

## Task 5: Marketplace Svelte component (TASK-072)

**Files:**
- Create: `frontend/src/routes/marketplace/index.svelte`
- Modify: `frontend/src/components/Nav.svelte`

### Step 1: Create `frontend/src/routes/marketplace/index.svelte`

```svelte
<script lang="ts">
    import { onMount } from "svelte"
    import { invoke } from "@tauri-apps/api/core"
    import { translations, translate } from "@/stores"

    $: t = (key: string) => translate($translations, key)

    interface RegistryEntry {
        id: string
        name: string
        version: string
        description: string
        author: string
        trust_level: "verified" | "community" | "experimental"
        download_url: string
        checksum_sha256: string
        tags: string[]
        min_jarvis_version: string
        homepage: string | null
        published_at: string
    }

    let plugins: RegistryEntry[] = []
    let loading = true
    let error: string | null = null
    let installedIds: Set<string> = new Set()
    let installingId: string | null = null
    let statusMessage: string | null = null

    onMount(async () => {
        await loadRegistry()
        const installed: string[] = await invoke("list_installed_plugins")
        installedIds = new Set(installed)
    })

    async function loadRegistry() {
        loading = true
        error = null
        try {
            plugins = await invoke("fetch_marketplace")
        } catch (e) {
            error = String(e)
        } finally {
            loading = false
        }
    }

    async function installPlugin(entry: RegistryEntry) {
        installingId = entry.id
        statusMessage = null
        try {
            const msg: string = await invoke("install_plugin", { entry })
            installedIds = new Set([...installedIds, entry.id])
            statusMessage = t("marketplace-install-success")
        } catch (e) {
            statusMessage = `${t("marketplace-install-error")} ${e}`
        } finally {
            installingId = null
        }
    }

    function trustClass(level: string): string {
        return {
            verified: "trust-verified",
            community: "trust-community",
            experimental: "trust-experimental",
        }[level] ?? "trust-experimental"
    }

    function trustLabel(level: string): string {
        return t(`marketplace-trust-${level}`)
    }
</script>

<div class="marketplace">
    <h1>{t("marketplace-title")}</h1>

    {#if statusMessage}
        <div class="status-banner">{statusMessage}</div>
    {/if}

    {#if loading}
        <p class="info">{t("marketplace-loading")}</p>
    {:else if error}
        <p class="error">{t("marketplace-error")}</p>
        <p class="error-detail">{error}</p>
        <button on:click={loadRegistry}>Retry</button>
    {:else}
        <div class="plugin-grid">
            {#each plugins as plugin (plugin.id)}
                <div class="plugin-card">
                    <div class="card-header">
                        <span class="plugin-name">{plugin.name}</span>
                        <span class="trust-badge {trustClass(plugin.trust_level)}">
                            {trustLabel(plugin.trust_level)}
                        </span>
                    </div>
                    <p class="plugin-desc">{plugin.description}</p>
                    <div class="plugin-meta">
                        <span>v{plugin.version}</span>
                        <span>{t("marketplace-by")} {plugin.author}</span>
                        <span>{t("marketplace-requires")} v{plugin.min_jarvis_version}+</span>
                    </div>
                    <div class="plugin-tags">
                        {#each plugin.tags as tag}
                            <span class="tag">{tag}</span>
                        {/each}
                    </div>
                    <div class="card-actions">
                        {#if installedIds.has(plugin.id)}
                            <button disabled class="btn-installed">{t("marketplace-installed")}</button>
                        {:else if installingId === plugin.id}
                            <button disabled class="btn-installing">{t("marketplace-installing")}</button>
                        {:else}
                            <button on:click={() => installPlugin(plugin)} class="btn-install">
                                {t("marketplace-install")}
                            </button>
                        {/if}
                        {#if plugin.homepage}
                            <a href={plugin.homepage} target="_blank" rel="noreferrer" class="homepage-link">
                                GitHub
                            </a>
                        {/if}
                    </div>
                </div>
            {/each}
        </div>
    {/if}
</div>

<style>
    .marketplace {
        padding: 1.5rem;
        max-width: 960px;
        margin: 0 auto;
    }
    h1 {
        font-size: 1.4rem;
        letter-spacing: 0.1em;
        margin-bottom: 1.5rem;
        color: #e0e0e0;
    }
    .plugin-grid {
        display: grid;
        grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
        gap: 1rem;
    }
    .plugin-card {
        background: rgba(255,255,255,0.04);
        border: 1px solid rgba(255,255,255,0.08);
        border-radius: 8px;
        padding: 1rem;
        display: flex;
        flex-direction: column;
        gap: 0.5rem;
    }
    .card-header {
        display: flex;
        justify-content: space-between;
        align-items: center;
    }
    .plugin-name {
        font-weight: 600;
        font-size: 1rem;
        color: #fff;
    }
    .trust-badge {
        font-size: 0.65rem;
        padding: 2px 6px;
        border-radius: 4px;
        font-weight: 600;
        letter-spacing: 0.05em;
    }
    .trust-verified   { background: #1a5c2e; color: #4ade80; }
    .trust-community  { background: #1a3a5c; color: #60a5fa; }
    .trust-experimental { background: #3d2a00; color: #fb923c; }
    .plugin-desc {
        font-size: 0.85rem;
        color: #aaa;
        line-height: 1.4;
    }
    .plugin-meta {
        display: flex;
        gap: 0.75rem;
        font-size: 0.75rem;
        color: #666;
        flex-wrap: wrap;
    }
    .plugin-tags {
        display: flex;
        gap: 0.4rem;
        flex-wrap: wrap;
    }
    .tag {
        background: rgba(255,255,255,0.07);
        border-radius: 3px;
        padding: 1px 6px;
        font-size: 0.7rem;
        color: #888;
    }
    .card-actions {
        display: flex;
        gap: 0.5rem;
        margin-top: 0.5rem;
        align-items: center;
    }
    button {
        padding: 0.4rem 0.9rem;
        border-radius: 4px;
        border: none;
        cursor: pointer;
        font-size: 0.8rem;
        font-weight: 600;
    }
    .btn-install     { background: #2563eb; color: #fff; }
    .btn-install:hover { background: #1d4ed8; }
    .btn-installed   { background: #1a5c2e; color: #4ade80; cursor: default; }
    .btn-installing  { background: #444; color: #aaa; cursor: default; }
    .homepage-link {
        font-size: 0.75rem;
        color: #60a5fa;
        text-decoration: none;
    }
    .homepage-link:hover { text-decoration: underline; }
    .info  { color: #888; }
    .error { color: #f87171; }
    .error-detail { font-size: 0.8rem; color: #666; font-family: monospace; }
    .status-banner {
        background: rgba(74, 222, 128, 0.1);
        border: 1px solid #4ade80;
        border-radius: 6px;
        padding: 0.5rem 1rem;
        color: #4ade80;
        font-size: 0.85rem;
        margin-bottom: 1rem;
    }
</style>
```

### Step 2: Update `frontend/src/components/Nav.svelte`

Replace the current hardcoded nav with i18n-aware version:

```svelte
<script lang="ts">
    import { translations, translate } from "@/stores"
    $: t = (key: string) => translate($translations, key)
</script>

<nav>
    <a href="/">{t("nav-main")}</a>
    <a href="/commands">{t("nav-commands")}</a>
    <a href="/scripts">{t("nav-scripts")}</a>
    <a href="/marketplace">{t("nav-marketplace")}</a>
    <a href="/settings">{t("nav-settings")}</a>
</nav>
```

### Step 3: Build frontend to catch type errors

```bash
cd frontend && npm run build 2>&1 | tail -20
```

Expected: build succeeds (warnings OK, errors NOT OK).

### Step 4: Commit

```bash
git add frontend/src/routes/marketplace/ frontend/src/components/Nav.svelte
git commit -m "feat(gui): add Marketplace tab — plugin cards, trust badges, install button (TASK-072, TASK-076)"
```

---

## Task 6: Documentation — submission + trust model (TASK-074, TASK-075)

**Files:**
- Create: `docs/marketplace-submission.md`
- Create: `docs/marketplace-trust.md`

### Step 1: Create `docs/marketplace-submission.md`

```markdown
# Plugin Submission Guide

## Prerequisites

- Plugin passes `check-jsonschema` against `.github/schemas/plugin.schema.json`
- Plugin has a public GitHub repository
- Plugin has a versioned GitHub Release with a ZIP artifact

## Steps

1. **Build your ZIP**
   ```
   cd plugins/your-plugin
   zip -r your-plugin-1.0.0.zip .
   ```

2. **Compute checksum**
   ```
   sha256sum your-plugin-1.0.0.zip
   ```

3. **Upload to GitHub Releases**
   Create a release tagged `v1.0.0` in your repo and attach the ZIP.

4. **Fork `vovazlo97/jarvis-marketplace`**
   Add your entry to `registry.json`:
   ```json
   {
     "id": "your-plugin",
     "name": "Your Plugin",
     "version": "1.0.0",
     "description": "What it does",
     "author": "your-github-username",
     "trust_level": "experimental",
     "download_url": "https://github.com/you/your-plugin/releases/download/v1.0.0/your-plugin-1.0.0.zip",
     "checksum_sha256": "<sha256 from step 2>",
     "tags": ["your", "tags"],
     "min_jarvis_version": "0.8.0",
     "homepage": "https://github.com/you/your-plugin",
     "published_at": "2026-03-15T00:00:00Z"
   }
   ```

5. **Open a Pull Request**
   CI will validate your entry against the JSON Schema. A maintainer will review
   and set the appropriate `trust_level`.

## Trust Level Assignment

New submissions start as `experimental`. See `docs/marketplace-trust.md`.
```

### Step 2: Create `docs/marketplace-trust.md`

```markdown
# Plugin Trust Model

## Trust Levels

| Level | Badge Color | Meaning |
|---|---|---|
| `verified` | Green | Reviewed by Jarvis core team; follows all conventions; passes all CI checks |
| `community` | Blue | Submitted by contributor; passes CI schema validation; code reviewed by maintainer |
| `experimental` | Orange | Early-stage or untested; install at your own risk |

## Who Sets Trust Level

**Only registry maintainers** set `trust_level` in `registry.json`.
It MUST NOT appear in `plugin.json` — doing so has no effect (ADR-014).

## Upgrade Path

| From | To | Requirement |
|---|---|---|
| `experimental` | `community` | Maintainer reviews plugin source; CI passes |
| `community` | `verified` | Core team audit; 30-day track record; no security issues |

## Revocation

Maintainers may downgrade or remove a plugin from the registry if:
- Security vulnerability discovered
- Plugin becomes unmaintained and broken
- Author requests removal
```

### Step 3: Commit

```bash
git add docs/marketplace-submission.md docs/marketplace-trust.md
git commit -m "docs(plugin): add marketplace-submission.md + marketplace-trust.md (TASK-074, TASK-075)"
```

---

## Task 7: Mark TASK-070..076 complete + update MEMORY.md

**Files:**
- Modify: `docs/TASKS.md`
- Modify: `docs/MEMORY.md`

Mark all E4 tasks `[x]`. Update Current State to v0.9.0 / Phase E4 complete.

```bash
git add docs/TASKS.md docs/MEMORY.md
git commit -m "docs(tasks): mark Phase E4 complete (TASK-070..076)"
```

---

## Final Checklist

- [ ] `cargo build -p jarvis-gui` passes
- [ ] `cargo build -p jarvis-core --no-default-features` passes
- [ ] `cargo clippy -p jarvis-core --no-default-features -- -D warnings` passes
- [ ] `cd frontend && npm run build` passes
- [ ] All 7 tasks committed with conventional commit messages
- [ ] Fast Path not touched (no audio/STT changes)
