# Plugin Sandbox Levels and Permissions Model

> Reference document for the Jarvis Lua sandbox system and `plugin.json` permissions flags.
> Accurate as of **v0.8.0** — schema and enforcement are stable from this version.

---

## Overview: Two-Layer Security Model

Jarvis uses **two separate, complementary layers** to control what a plugin can do:

| Layer | Where set | Who enforces | Purpose |
|---|---|---|---|
| **Sandbox level** | `command.toml` → `sandbox = "..."` | Lua engine at runtime | Hard enforcement — blocks disallowed API calls with a runtime error |
| **Permissions** | `plugin.json` → `permissions { ... }` | Declarative only (v0.8.0) | Informs users what the plugin claims to need — not yet enforced by runtime |

**Important:** sandbox level is the actual security boundary. A plugin that sets `permissions.network = false` but uses `sandbox = "standard"` can still call `jarvis.http.*`. Permissions in `plugin.json` are a trust signal for users and reviewers, not a runtime gate.

Always set both consistently.

---

## Sandbox Levels

Set `sandbox` in `command.toml` for each command. The default when omitted is `standard`.

```toml
[[commands]]
id      = "my-command"
type    = "lua"
script  = "script.lua"
sandbox = "standard"   # "minimal" | "standard" | "full"
timeout = 5000
```

### API availability by sandbox level

| API | minimal | standard | full |
|---|---|---|---|
| `jarvis.log(level, msg)` | ✅ | ✅ | ✅ |
| `jarvis.print(...)` | ✅ | ✅ | ✅ |
| `jarvis.sleep(ms)` | ✅ | ✅ | ✅ |
| `jarvis.speak(text)` | ✅ | ✅ | ✅ |
| `jarvis.audio.play(path)` | ✅ | ✅ | ✅ |
| `jarvis.audio.play_ok()` | ✅ | ✅ | ✅ |
| `jarvis.audio.stop()` | ✅ | ✅ | ✅ |
| `jarvis.context.language` | ✅ | ✅ | ✅ |
| `jarvis.context.slots.*` | ✅ | ✅ | ✅ |
| `jarvis.system.open(url_or_path)` | ✅ | ✅ | ✅ |
| `jarvis.system.notify(title, msg)` | ✅ | ✅ | ✅ |
| `jarvis.system.env(name)` | ✅ | ✅ | ✅ |
| `jarvis.system.platform` | ✅ | ✅ | ✅ |
| `jarvis.sysinfo.cpu_usage()` | ✅ | ✅ | ✅ |
| `jarvis.sysinfo.memory()` | ✅ | ✅ | ✅ |
| `jarvis.http.get(url, headers?)` | ❌ | ✅ | ✅ |
| `jarvis.http.post(url, body?, headers?)` | ❌ | ✅ | ✅ |
| `jarvis.http.post_json(url, data, headers?)` | ❌ | ✅ | ✅ |
| `jarvis.http.json(url)` | ❌ | ✅ | ✅ |
| `jarvis.state.get(key)` | ❌ | ✅ | ✅ |
| `jarvis.state.set(key, value)` | ❌ | ✅ | ✅ |
| `jarvis.state.delete(key)` | ❌ | ✅ | ✅ |
| `jarvis.state.clear()` | ❌ | ✅ | ✅ |
| `jarvis.state.keys()` | ❌ | ✅ | ✅ |
| `jarvis.state.all()` | ❌ | ✅ | ✅ |
| `jarvis.fs.*` (relative paths, command folder only) | ❌ | ✅ | ✅ |
| `jarvis.fs.*` (absolute paths, any location) | ❌ | ❌ | ✅ |
| `jarvis.system.clipboard.get()` | ✅ | ✅ | ✅ |
| `jarvis.system.clipboard.set(text)` | ❌ | ❌ | ✅ |
| `jarvis.system.exec(cmd, args?)` | ❌ | ❌ | ✅ |

### `minimal`

The most restricted level. Suitable for commands that only need to play audio, show notifications, read context, or report system stats.

```toml
sandbox = "minimal"
```

**Use when:** your script only logs, notifies, plays audio, reads language/slots, or queries CPU/RAM.

**Lua standard library available:** `table`, `string`, `math`

### `standard` *(default)*

The recommended level for most plugins. Adds HTTP, persistent state, and filesystem access within the command's own folder.

```toml
sandbox = "standard"
```

**Use when:** your script fetches data from an API, stores results between calls, or reads/writes files in the command folder.

**Lua standard library available:** `table`, `string`, `math`, `utf8`

**Note:** `sandbox = "standard"` is the default when the field is omitted. If you are unsure which level to use, start here.

### `full`

Grants maximum access. Required for running arbitrary shell commands, writing to the clipboard, or accessing paths outside the command folder.

```toml
sandbox = "full"
```

**Use when:** your script must launch external programs, read system files in arbitrary locations, or write to the clipboard.

**Lua standard library available:** `table`, `string`, `math`, `utf8`, `os` (with `os.execute`, `os.exit`, `os.remove`, `os.rename`, `os.setlocale` removed)

> **Security note:** `full` sandbox commands can run any shell command the OS user is permitted to run. Use it only when there is no alternative. Declare `permissions.processes = true` in `plugin.json` when using `jarvis.system.exec()`.

---

## File System Path Rules

`jarvis.fs.*` enforces path boundaries based on sandbox level. All paths are resolved relative to the **command folder** (the directory that contains `command.toml` and the Lua script).

### `standard` — command folder only

| Path type | Example | Result |
|---|---|---|
| Relative, within folder | `"data.json"` | ✅ Allowed → resolves to `commands/my-cmd/data.json` |
| Relative, within subfolder | `"cache/result.json"` | ✅ Allowed |
| Relative, traversal attempt | `"../../secrets.txt"` | ❌ Blocked — "Path escapes command folder" |
| Absolute path | `"C:/Users/..."` | ❌ Blocked — "Absolute paths not allowed in this sandbox" |

### `full` — expanded access

| Path type | Example | Result |
|---|---|---|
| Relative, any depth | `"../../anywhere"` | ✅ Allowed |
| Absolute path | `"C:/Users/me/Documents/file.txt"` | ✅ Allowed |

### State storage

`jarvis.state.*` stores data in `.state.json` inside the command folder. It is scoped per command — two commands cannot share state unless they read each other's `.state.json` via `jarvis.fs.*`.

State values can be strings, numbers, booleans, or nested Lua tables.

---

## Permissions in `plugin.json`

The `permissions` block in `plugin.json` is a declarative manifest of what the plugin intends to use. Set flags to `true` honestly — reviewers and users rely on these declarations.

```json
"permissions": {
  "filesystem": false,
  "network": false,
  "processes": false
}
```

### When to set each flag

| Flag | Set to `true` when | Corresponding sandbox API |
|---|---|---|
| `network` | Plugin uses `jarvis.http.*` | `standard` or `full` |
| `filesystem` | Plugin reads/writes files outside its command folder | `full` |
| `processes` | Plugin uses `jarvis.system.exec()` | `full` |

**Intra-plugin fs (command folder only) does not require `filesystem: true`.** It is normal for a plugin with `filesystem: false` to use `jarvis.state.*` or `jarvis.fs.read("local.json")` — that access is scoped to the command folder and considered internal.

### Principle of least privilege

Always use the lowest sandbox level and fewest permissions that meet your requirements:

1. Start with `sandbox = "minimal"` and `all permissions: false`
2. Add `standard` + `network: true` only if you need HTTP
3. Escalate to `full` + `processes: true` only if you need shell execution
4. Never use `full` just for convenience

---

## Choosing the Right Sandbox

| What you need to do | Sandbox | Permissions to set |
|---|---|---|
| Log a message, play audio, show notification | `minimal` | none |
| Read current language, extract slots | `minimal` | none |
| Report CPU/RAM stats | `minimal` | none |
| Fetch JSON from a public API | `standard` | `network: true` |
| Remember a value between calls | `standard` | none |
| Read/write a file in the command folder | `standard` | none |
| Open a URL or file with the default app | `minimal` | none |
| Run a shell command (`hostname`, `dir`, etc.) | `full` | `processes: true` |
| Read a file anywhere on disk | `full` | `filesystem: true` |
| Write to clipboard | `full` | none (internal) |

---

## Runtime Errors When Sandbox Is Exceeded

When a script tries to call an API that is not available at its sandbox level, the Lua engine raises a runtime error and the command fails. The error is logged and `play_notfound.wav` is played.

Common error messages:

| Error message | Cause |
|---|---|
| `"Absolute paths not allowed in this sandbox"` | `jarvis.fs.*` called with an absolute path in `standard` sandbox |
| `"Path escapes command folder"` | `jarvis.fs.*` called with `../../` traversal in `standard` sandbox |
| `"Write not allowed in this sandbox"` | `jarvis.fs.write/append/mkdir/remove` called in `minimal` sandbox |
| `"attempt to index a nil value (field 'http')"` | `jarvis.http.*` called in `minimal` sandbox |
| `"attempt to index a nil value (field 'exec')"` | `jarvis.system.exec` called in `standard` sandbox |

To diagnose: check the startup log and runtime log in `APP_LOG_DIR`. Set `sandbox = "full"` temporarily to confirm the API works, then downgrade to the minimum required level.

---

## Related Documents

| Document | Purpose |
|---|---|
| [`docs/plugin.md`](plugin.md) | Full Lua API function signatures |
| [`docs/plugin-tutorial.md`](plugin-tutorial.md) | Step-by-step plugin creation guide |
| [`docs/plugin-contribution.md`](plugin-contribution.md) | Contribution rules and PR checklist |
| [`plugins/hello-world/`](../plugins/hello-world/) | Example: minimal sandbox, slots |
| [`plugins/system-info/`](../plugins/system-info/) | Example: sysinfo API |
| [`plugins/automation-stub/`](../plugins/automation-stub/) | Example: HTTP (standard) + exec (full) |
