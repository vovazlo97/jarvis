# Jarvis Plugin Directory

This directory contains community and third-party plugins for Jarvis.

At startup, Jarvis scans `plugins/` one level deep and loads any valid `plugin.json` manifests found in subdirectories.

---

## Directory Layout

Each plugin lives in its own subdirectory:

```
plugins/
└── my-plugin/
    ├── plugin.json          ← required manifest (see schema below)
    ├── commands/            ← optional TOML command packs
    │   └── my-commands.toml
    └── scripts/             ← optional Lua scripts
        └── my-script.lua
```

---

## plugin.json Schema

Every plugin **must** include a `plugin.json` at the root of its plugin directory.

```json
{
  "id": "my-plugin",
  "version": "1.0.0",
  "name": "My Plugin",
  "description": "What this plugin does",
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

### Required fields

| Field | Type | Description |
|---|---|---|
| `id` | string | Unique kebab-case identifier (e.g. `my-plugin`) |
| `version` | string | Semver string (e.g. `1.0.0`) |
| `name` | string | Human-readable display name |
| `description` | string | Short description of plugin purpose |
| `author` | string | GitHub username or org |

### Optional fields

| Field | Type | Description |
|---|---|---|
| `commands` | string[] | Command IDs provided by this plugin |
| `agents` | string[] | Agent IDs registered by this plugin |
| `capabilities` | string[] | Capability tags (e.g. `"automation"`, `"web"`) |
| `permissions.filesystem` | bool | Requests disk read/write access (default: `false`) |
| `permissions.network` | bool | Requests network access (default: `false`) |
| `permissions.processes` | bool | Requests process spawn access (default: `false`) |
| `endpoint` | string\|null | Optional HTTP endpoint for agent communication |
| `signature` | string\|null | Optional cryptographic signature |

---

## Command Types

Commands defined in `commands/*.toml` support the following types:

| Type | Description |
|---|---|
| `exe` | Launches an executable |
| `lua` | Runs a Lua script via the embedded interpreter |
| `cli` | Runs a shell command |
| `voice` | Voice-only trigger (no action — for wake-word extensions) |
| `terminate` | Kills a running process |

---

## Sandbox Levels

| Level | Description |
|---|---|
| `none` | No sandbox — full system access |
| `standard` | Restricted to plugin directory + declared permissions |
| `strict` | Read-only, no network, no process spawn |

Default is `standard`. Permissions are **deny-by-default** — you must explicitly set `true` in `plugin.json`.

---

## How Scanning Works

At startup, `scan_plugins_dir()` reads every subdirectory of `plugins/` that contains a `plugin.json`. Invalid or missing manifests are skipped with a warning — they do not crash startup.

- Scanning happens **before** audio and Fast Path init
- Plugins cannot hook into the Fast Path directly (no LLM calls, no blocking I/O)
- New plugin → new Event Bus subscriber (see `docs/plugin-contribution.md`)

---

## Testing Locally

1. Create `plugins/<your-id>/plugin.json` with required fields
2. Run `cargo run --package jarvis-app`
3. Check startup log for: `Plugin loaded: <name> v<version> (id=<id>)`

If the plugin does not appear, check the log for `Skipping plugin` warnings.

---

## Contributing a Plugin

See [`docs/plugin-contribution.md`](../docs/plugin-contribution.md) for full contribution conventions, testing requirements, and PR checklist.
