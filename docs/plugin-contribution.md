# Plugin Contribution Conventions

This document describes the standards and conventions for contributing plugins to Jarvis.

Applies from **v0.8.0** — the `plugin.json` schema is stable from this version onwards.

---

## Plugin ID Naming

- **Format:** kebab-case, all lowercase, no spaces (e.g. `my-awesome-plugin`)
- **Must be unique** across all plugins in the directory
- **No reserved prefixes** (`jarvis-`, `core-`) — those are reserved for built-in modules
- **Examples of valid IDs:** `weather-fetch`, `clipboard-manager`, `git-status-reporter`
- **Examples of invalid IDs:** `My Plugin`, `jarvis-core`, `plugin_v2`

---

## Directory Layout

```
plugins/
└── <plugin-id>/
    ├── plugin.json          ← required; must be at root of plugin dir
    ├── commands/            ← optional TOML command packs
    │   └── *.toml
    └── scripts/             ← optional Lua scripts
        └── *.lua
```

`scan_plugins_dir()` reads **one level deep** only. Nested plugin directories are not supported.

---

## plugin.json — Required Fields

All fields listed below are required. Missing or empty fields cause the plugin to be skipped at startup.

```json
{
  "id": "my-plugin",
  "version": "1.0.0",
  "name": "My Plugin",
  "description": "Short description of what this plugin does",
  "author": "your-github-username",
  "commands": [],
  "agents": [],
  "capabilities": [],
  "permissions": {
    "filesystem": false,
    "network": false,
    "processes": false
  },
  "endpoint": null,
  "signature": null
}
```

Follow the full schema reference in [`plugins/README.md`](../plugins/README.md).

---

## How scan_plugins_dir() Discovers Plugins

At Jarvis startup (`main.rs`), the following happens:

1. Jarvis checks if `<APP_DIR>/plugins/` exists
2. If yes, calls `manifest::scan_plugins_dir(&plugins_dir)`
3. For each subdirectory, loads `plugin.json` and validates it
4. Invalid manifests are **skipped with a WARN** — startup continues normally
5. Valid manifests are logged: `Plugin loaded: <name> v<version> (id=<id>)`

This scan runs **before** audio and intent init, and **after** command registry load.

---

## Agent Registration Pattern

Plugins that register agents should subscribe to the Event Bus in a background task:

```rust
use jarvis_core::eventbus;

pub fn register_my_agent() {
    let mut rx = eventbus::subscribe().unwrap();
    tokio::spawn(async move {
        while let Ok(event) = rx.recv().await {
            // handle events relevant to this agent
        }
    });
}
```

- **Do not** call this from the Fast Path
- **Do not** block the Event Bus receiver — use `tokio::spawn` for any async work
- **One agent = one subscriber** — don't reuse receivers across agents

---

## Fast Path Constraints (Hard Rules)

Plugins MUST NOT:

- Make LLM API calls in any code path triggered by a voice command within <250ms
- Perform blocking HTTP or network I/O in the hot path
- Read large files during command execution
- Call `thread::sleep` or equivalent blocking ops in event handlers

Violation = **automatic PR rejection**.

See [`.claude/rules/fast-path.md`](../.claude/rules/fast-path.md) for the full rule set.

---

## Testing Requirements

Before opening a PR, verify:

### 1. plugin.json parses correctly

```bash
# Drop plugin into plugins/ and run
cargo run --package jarvis-app 2>&1 | grep "PluginLoader\|Plugin loaded\|Skipping plugin"
# Expected: "Plugin loaded: <name> v<version> (id=<id>)"
```

### 2. Commands load without errors

```bash
cargo run --package jarvis-app 2>&1 | grep "Commands initialized"
# Should not show parse errors for your plugin's commands
```

### 3. Lua scripts run (if applicable)

```bash
cargo test --package jarvis-core -- scripts
```

### 4. Clippy clean

```bash
cargo clippy -- -D warnings
```

### 5. Full test suite passes

```bash
cargo test --package jarvis-core
```

---

## Contribution Checklist

Before submitting a PR:

- [ ] `plugin.json` is present and has all required fields
- [ ] Plugin ID is kebab-case, unique, no reserved prefix
- [ ] No Fast Path violations (no LLM calls, no blocking I/O in hot path)
- [ ] `cargo clippy -- -D warnings` passes
- [ ] `cargo test --package jarvis-core` passes
- [ ] Startup log shows `Plugin loaded: ...` for your plugin
- [ ] If adding agents: uses Event Bus subscription pattern (not direct calls)
- [ ] Permissions declared in `plugin.json` match actual usage (`false` by default)
- [ ] Plugin does not write to `resources/` or `target/` (use `APP_CONFIG_DIR` instead)

---

## PR Rejection Triggers

PRs will be rejected if:

| Issue | Reason |
|---|---|
| Missing `plugin.json` | Scan will skip silently — plugin won't load |
| `id`, `version`, or `name` is empty | Validation fails at startup |
| LLM API call in command handler | Fast Path violation |
| Blocking I/O in event handler | Fast Path violation |
| Writes to `resources/` at runtime | Data loss on rebuild (ADR-010) |
| Plugin ID has spaces or uppercase | Naming convention violation |

---

## API Stability Guarantee

From **v0.8.0**, the following are considered stable:

- `plugin.json` schema (all documented fields)
- `scan_plugins_dir()` discovery behavior (one level deep, skips invalid)
- Event Bus subscription pattern (`eventbus::subscribe()`)
- `PluginManifest` struct fields

Changes to these will be accompanied by a semver minor or major bump.

---

## Questions & Support

- Open an issue with label `plugin` on GitHub
- See [`docs/plugin.md`](plugin.md) for the full Lua API and slot extraction reference
- See [`plugins/README.md`](../plugins/README.md) for the manifest schema quick reference
