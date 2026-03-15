# Plugin Compatibility Policy

> Semver guarantees and breaking-change rules for the Jarvis plugin API.
> Stable from **v0.8.0** — plugins written against v0.8.0 will continue to work across minor version bumps.

---

## What Is the Plugin API?

The plugin API is the contract between Jarvis core and plugin authors. It consists of everything a plugin author directly depends on:

| Layer | What it includes |
|---|---|
| **`plugin.json` schema** | All documented fields (`id`, `version`, `name`, `description`, `author`, `commands`, `agents`, `capabilities`, `permissions`, `endpoint`, `signature`) |
| **`command.toml` format** | All documented fields (`id`, `type`, `script`, `sandbox`, `timeout`, `phrases`, `patterns`, `slots`, `sounds`, `allow_chaining`, etc.) |
| **Lua API** | All `jarvis.*` module names, function names, argument types, and return types |
| **Sandbox levels** | Which `jarvis.*` APIs are available at `minimal`, `standard`, and `full` |
| **Plugin discovery** | `scan_plugins_dir()` behavior: one level deep, loads `plugin.json` from each subdirectory, non-fatal on error |
| **Event Bus subscription** | `eventbus::subscribe()` signature and `JarvisEvent` enum variants used by plugins |

Everything not listed above — including Rust internal types, function implementations, log message formats, and file layout inside crates — carries **no compatibility guarantee**.

---

## Stability Tiers

### Stable *(protected from v0.8.0)*

These interfaces are versioned and will not change without a migration guide and a semver major or minor bump as described below.

| Interface | Stable since |
|---|---|
| `plugin.json` required fields (`id`, `version`, `name`, `description`, `author`) | v0.8.0 |
| `plugin.json` optional fields (`commands`, `agents`, `capabilities`, `permissions`, `endpoint`, `signature`) | v0.8.0 |
| `command.toml` fields (`id`, `type`, `script`, `sandbox`, `timeout`, `phrases`, `slots`, `allow_chaining`) | v0.8.0 |
| `jarvis.log`, `jarvis.print`, `jarvis.sleep`, `jarvis.speak` | v0.8.0 |
| `jarvis.audio.play`, `jarvis.audio.play_ok`, `jarvis.audio.stop` | v0.8.0 |
| `jarvis.context.language`, `jarvis.context.slots` | v0.8.0 |
| `jarvis.system.open`, `jarvis.system.notify`, `jarvis.system.env`, `jarvis.system.platform` | v0.8.0 |
| `jarvis.system.exec` (full sandbox) | v0.8.0 |
| `jarvis.system.clipboard.get`, `jarvis.system.clipboard.set` | v0.8.0 |
| `jarvis.http.get`, `jarvis.http.post`, `jarvis.http.post_json`, `jarvis.http.json` | v0.8.0 |
| `jarvis.state.get`, `jarvis.state.set`, `jarvis.state.delete`, `jarvis.state.clear`, `jarvis.state.keys`, `jarvis.state.all` | v0.8.0 |
| `jarvis.fs.read`, `jarvis.fs.write`, `jarvis.fs.append`, `jarvis.fs.exists`, `jarvis.fs.is_file`, `jarvis.fs.is_dir`, `jarvis.fs.list`, `jarvis.fs.mkdir`, `jarvis.fs.remove` | v0.8.0 |
| `jarvis.sysinfo.cpu_usage`, `jarvis.sysinfo.memory` | v0.8.0 |
| Sandbox level assignments (which APIs at `minimal` / `standard` / `full`) | v0.8.0 |
| `scan_plugins_dir()` discovery rules (one level deep, non-fatal) | v0.8.0 |

### Experimental *(may change in minor versions)*

These are functional but not yet finalized. They may change shape before becoming stable. Watch the CHANGELOG when upgrading.

| Interface | Notes |
|---|---|
| `plugin.json` permissions enforcement | Currently **declarative only** — runtime enforcement is planned but not yet implemented. The `permissions` block is a trust signal, not a gate. |
| `jarvis.speak(text)` | Logs only (TTS not implemented). Signature is stable; behavior will change when TTS is added. |
| `endpoint` and `signature` fields in `plugin.json` | Reserved for future remote agent and manifest signing — schema is stable, semantics are not. |
| Agent Registry Rust API | `agent_registry::register` / `unregister` — stable for Lua plugins but may change for Rust plugins before v1.0. |
| `JarvisEvent` enum variants | New variants may be added (additive). Existing variants used by current plugins are stable. |

### Internal *(no guarantees)*

Do not depend on these in your plugins. They can change at any time without notice.

- Rust struct layouts (`PluginManifest`, `JCommand`, `JCommandsList`, etc.)
- Log message formats and log levels
- `.state.json` file format (use `jarvis.state.*` API, not direct file access)
- Internal crate module paths (`jarvis_core::lua::*`, `jarvis_core::plugin::*`, etc.)
- `command.toml` field names for undocumented/hidden fields
- Startup timing and initialization order (other than: plugins load before Command Registry)

---

## Semver Guarantees

### Patch releases (`x.y.Z`)

- Bug fixes only
- No changes to the plugin API surface
- Safe to upgrade without testing plugins

### Minor releases (`x.Y.0`)

Only **additive** changes to the plugin API:

- New `jarvis.*` functions or modules added
- New optional fields added to `plugin.json` or `command.toml`
- New `JarvisEvent` variants added
- Experimental interfaces may change or be promoted to stable

**Your existing plugins will not break on a minor version upgrade.**

### Major releases (`X.0.0`)

May contain breaking changes to stable interfaces. When a breaking change is made:

1. The change is announced in `CHANGELOG.md` under `### Breaking Changes`
2. A migration guide is published in `docs/migrations/`
3. At least one minor version of deprecation notice precedes removal (see Deprecation Process below)

---

## What Counts as a Breaking Change

The following require a **major version bump** or a **deprecation cycle**:

| Change | Reason |
|---|---|
| Removing a `jarvis.*` function or module | Plugins calling it will fail at runtime |
| Renaming a `jarvis.*` function | Same effect as removal |
| Changing a `jarvis.*` function's argument types or count | Runtime error or silent wrong behaviour |
| Changing a `jarvis.*` function's return type or structure | Script logic breaks |
| Removing a required `plugin.json` field | Plugins pass validation but core rejects them |
| Removing a `command.toml` field | Commands silently drop behaviour |
| Moving a `jarvis.*` function to a higher sandbox level | Existing commands stop working unless authors raise their sandbox |
| Changing `scan_plugins_dir()` discovery path from `plugins/` | All installed plugins stop loading |
| Removing or renaming `JarvisEvent` variants used by current plugins | Event Bus subscribers break |

---

## What Is NOT a Breaking Change

The following can happen in **any release** without incrementing the major version:

- Adding new `jarvis.*` functions or modules
- Adding new optional fields to `plugin.json` or `command.toml`
- Adding new `JarvisEvent` variants
- Moving a `jarvis.*` function to a **lower** sandbox level (more permissive — always safe)
- Improving error messages or adding more detail to log output
- Performance improvements with the same observable behaviour
- Internal Rust refactoring that does not affect the Lua API surface
- Changing `permissions` enforcement from declarative to runtime-enforced (this tightens security but follows the declared intent)

---

## Deprecation Process

When a stable interface needs to be changed:

1. **Deprecation notice** — added to the relevant docs and CHANGELOG in a minor release. The old interface continues to work.
2. **One minor version minimum** — the deprecated interface remains functional for at least one full minor release after the notice.
3. **Migration guide** — published alongside the deprecation notice, showing exactly what to change.
4. **Removal** — only in a major release, referenced in CHANGELOG under `### Breaking Changes`.

Example timeline for deprecating `jarvis.old_fn()`:

```
v0.8.0  — jarvis.old_fn() is stable
v0.9.0  — DEPRECATED: jarvis.old_fn() — use jarvis.new_fn() instead (migration guide published)
v1.0.0  — jarvis.old_fn() removed (breaking change, CHANGELOG entry)
```

---

## Current Status (v0.8.0)

### Stable interfaces

All items in the [Stable table above](#stable-protected-from-v080) are stable from v0.8.0.

### Known experimental items to watch

| Item | Expected stabilization |
|---|---|
| `permissions` runtime enforcement | v0.9.0 (Marketplace MVP — plugins will be validated against declared permissions) |
| `jarvis.speak(text)` TTS behaviour | Post-v1.0 (when TTS backend is implemented) |
| Remote plugin `endpoint` | v0.9.0 (Marketplace MVP) |
| Manifest `signature` verification | v0.9.0 (trust model) |

### Checking for breaking changes

Before upgrading Jarvis in a project that uses plugins:

```bash
# Check CHANGELOG for breaking changes since your current version
cat CHANGELOG.md | grep -A 20 "Breaking Changes"

# Check docs/migrations/ for any available migration guides
ls docs/migrations/ 2>/dev/null || echo "No migrations needed"
```

---

## Related Documents

| Document | Purpose |
|---|---|
| [`docs/plugin.md`](plugin.md) | Full Lua API function signatures |
| [`docs/plugin-sandbox.md`](plugin-sandbox.md) | Sandbox levels and permissions model |
| [`docs/plugin-tutorial.md`](plugin-tutorial.md) | Step-by-step plugin creation guide |
| [`docs/plugin-contribution.md`](plugin-contribution.md) | Contribution rules and PR checklist |
| [`CHANGELOG.md`](../CHANGELOG.md) | All changes per version, including breaking changes |
