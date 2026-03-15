# Jarvis Plugin Tutorial

> Step-by-step guide: build a working plugin from scratch, test it locally, and prepare it for contribution.

**Time to complete:** ~20 minutes
**Result:** A fully working plugin loaded at Jarvis startup, responding to voice commands

---

## What You Will Build

A plugin called `my-greeter` that responds to "hello Jarvis" and says hello back.
By the end you will understand the complete plugin lifecycle — scaffold → command → Lua script → test → publish.

---

## Prerequisites

| Tool | Required version | Check |
|---|---|---|
| Rust | 1.75+ | `rustc --version` |
| Cargo | (bundled with Rust) | `cargo --version` |
| Jarvis | built from source | `cargo build --package jarvis-app` |

Clone the repo and make sure `cargo build --package jarvis-app` passes before continuing.

---

## Step 1 — Scaffold: Create the Plugin Structure

Every plugin lives in its own subdirectory under `plugins/` at the project root.

### 1.1 Create the directory

```bash
mkdir -p plugins/my-greeter/commands/my-greeter
```

Your directory tree will look like this:

```
plugins/
└── my-greeter/
    ├── plugin.json              ← required manifest
    └── commands/
        └── my-greeter/
            ├── command.toml     ← voice command definition
            └── greet.lua        ← Lua script (we add this in Step 3)
```

### 1.2 Create `plugin.json`

`plugin.json` is the manifest — Jarvis won't load the plugin without it.

```json
{
  "id": "my-greeter",
  "version": "1.0.0",
  "name": "My Greeter",
  "description": "Responds to hello with a personalised greeting",
  "author": "your-github-username",
  "commands": ["my-greeter"],
  "agents": [],
  "capabilities": ["demo"],
  "permissions": {
    "filesystem": false,
    "network": false,
    "processes": false
  },
  "endpoint": null,
  "signature": null
}
```

**Key rules for `id`:**
- kebab-case, all lowercase, no spaces
- Must be globally unique across all plugins
- No reserved prefixes (`jarvis-`, `core-`)

### 1.3 Verify the manifest loads

Build and run, then grep the startup log:

```bash
cargo build --package jarvis-app
cargo run --package jarvis-app 2>&1 | grep -i "pluginloader\|plugin loaded"
```

Expected output:

```
PluginLoader: found 4 plugin(s) in plugins/
  Plugin loaded: My Greeter v1.0.0 (id=my-greeter)
```

If you see `Skipping plugin` instead, check that `id`, `version`, and `name` are all non-empty strings.

> **How discovery works:** at startup, Jarvis scans `plugins/` one level deep, reads `plugin.json` from each subdirectory, validates it, and merges any command packs it finds **before** loading the Command Registry. Invalid manifests produce a `WARN` log and are silently skipped — startup continues normally.

---

## Step 2 — Add a Command

A command pack is a TOML file that tells Jarvis which voice phrases trigger which action.

### 2.1 Start with a CLI command (simplest case)

Create `plugins/my-greeter/commands/my-greeter/command.toml`:

```toml
[[commands]]
id      = "my-greeter.hello"
type    = "cli"
cli_cmd = "echo"
cli_args = ["Hello from my-greeter!"]

[commands.phrases]
en = ["hello jarvis", "hey jarvis", "hi jarvis"]
ru = ["привет джарвис", "привет ярвис"]
```

Build and check the command is loaded:

```bash
cargo run --package jarvis-app 2>&1 | grep "Commands initialized"
```

Expected: `Commands initialized. Count: N` where N is one more than before.

### 2.2 Choose the right command type

| `type` | When to use | Key fields |
|---|---|---|
| `cli` | Run any shell command | `cli_cmd`, `cli_args` |
| `lua` | Custom logic, API calls, slots | `script`, `sandbox`, `timeout` |
| `exe` | Launch a .exe or .ahk script | `exe_path`, `exe_args` |
| `url` | Open a URL in the browser | `cli_cmd` (the URL) |
| `voice` | Play a sound, no action | — |

For anything beyond launching a program or URL, use `lua`.

### 2.3 Sandbox levels for Lua commands

Set `sandbox` in `command.toml` based on what your script needs:

| `sandbox` | What you get |
|---|---|
| `minimal` | Core APIs only: `jarvis.log`, `jarvis.audio`, `jarvis.context` |
| `standard` *(default)* | + HTTP, file system (command folder only), persistent state |
| `full` | + `jarvis.system.exec()`, clipboard write, expanded fs paths |

**Rule of least privilege:** always start with `minimal` and raise only when needed. Declare the matching `permissions` flags in `plugin.json` honestly.

---

## Step 3 — Write a Lua Script

CLI commands are enough for simple launches. Use Lua when you need logic, API calls, or slot extraction.

### 3.1 Replace the CLI command with a Lua command

Update `plugins/my-greeter/commands/my-greeter/command.toml`:

```toml
[[commands]]
id      = "my-greeter.hello"
type    = "lua"
script  = "greet.lua"
sandbox = "standard"
timeout = 3000

[commands.phrases]
en = ["hello jarvis", "hey jarvis", "hi jarvis"]
ru = ["привет джарвис", "привет ярвис"]
```

### 3.2 Write `greet.lua`

Create `plugins/my-greeter/commands/my-greeter/greet.lua`:

```lua
-- my-greeter plugin
-- Greets the user based on their current language setting.

local lang = jarvis.context.language   -- "en", "ru", etc.

local msg
if lang == "ru" then
    msg = "Привет! Я здесь и слушаю."
else
    msg = "Hello! I'm here and listening."
end

jarvis.log("info", "my-greeter: " .. msg)
jarvis.system.notify("Jarvis", msg)
jarvis.audio.play_ok()

return { chain = false }
```

**The `return { chain = false }` line** tells Jarvis to stop listening for chained commands after execution. Use `chain = true` if you want Jarvis to keep listening for a follow-up command.

### 3.3 Core Lua API at a glance

All `jarvis.*` APIs are available based on sandbox level:

| Module | Availability | Key functions |
|---|---|---|
| `jarvis.log(level, msg)` | always | `"debug"`, `"info"`, `"warn"`, `"error"` |
| `jarvis.audio.play_ok()` | always | plays the default ok sound |
| `jarvis.audio.play(path)` | always | plays a custom .wav file |
| `jarvis.context.language` | always | current language string, e.g. `"en"` |
| `jarvis.context.slots` | always | table of extracted named entities |
| `jarvis.system.notify(title, msg)` | always | desktop notification |
| `jarvis.system.open(url_or_path)` | always | opens with default app |
| `jarvis.sysinfo.cpu_usage()` | always | CPU % as float |
| `jarvis.sysinfo.memory()` | always | `{total_mb, used_mb, free_mb, percent}` |
| `jarvis.http.get(url)` | standard, full | HTTP GET → `{ok, status, body}` |
| `jarvis.http.json(url)` | standard, full | GET + auto-parse JSON → Lua table |
| `jarvis.state.get(key)` | standard, full | persistent key-value store |
| `jarvis.state.set(key, val)` | standard, full | persist a string value |
| `jarvis.fs.read(path)` | standard, full | read file contents |
| `jarvis.fs.write(path, content)` | standard, full | write file |
| `jarvis.system.exec(cmd, args?)` | **full only** | run shell cmd → `{success, stdout, stderr, code}` |

> Full API reference with all signatures: [`docs/plugin.md`](plugin.md)

### 3.4 Reading slots (named entity extraction)

Slots let your command capture a word from the utterance — for example, a name or city.

In `command.toml`:

```toml
[[commands]]
id      = "my-greeter.hello-name"
type    = "lua"
script  = "greet.lua"
sandbox = "standard"
timeout = 3000

[commands.phrases]
en = ["hello {name}", "hi {name}", "greet {name}"]
ru = ["привет {name}", "поздоровайся с {name}"]

[commands.slots.name]
entity = "person name"
```

In `greet.lua`:

```lua
local name = jarvis.context.slots.name or "World"
local msg = "Hello, " .. name .. "!"
jarvis.system.notify("Jarvis", msg)
jarvis.audio.play_ok()
return { chain = false }
```

> **Note:** Slot extraction requires the GLiNER model. If it is disabled or unavailable, `jarvis.context.slots.name` will be `nil` — always provide a fallback value with `or "default"`.

---

## Step 4 — Test Locally

### 4.1 Check plugin and command loading

```bash
cargo run --package jarvis-app 2>&1 | grep -E "PluginLoader|Plugin loaded|Commands initialized|parse"
```

A healthy startup looks like:

```
PluginLoader: found 4 plugin(s) in plugins/
  Plugin loaded: My Greeter v1.0.0 (id=my-greeter)
  PluginLoader: 1 command pack(s) from plugin 'my-greeter'
Commands initialized. Count: 14, List: [...]
```

### 4.2 Trigger the command

**By voice:** say one of your configured phrases after the wake word.

**By text (GUI):** open the Jarvis GUI → text input → type your phrase → press Enter.

### 4.3 Read the logs

Logs are written to `APP_LOG_DIR` (on Windows: `%APPDATA%\com.priler.jarvis\logs\`).

Your `jarvis.log("info", ...)` calls appear as:

```
[INFO] [Lua] my-greeter: Hello! I'm here and listening.
```

### 4.4 Common errors and fixes

| Error in log | Cause | Fix |
|---|---|---|
| `Skipping plugin 'my-greeter': ...` | Missing or empty field in `plugin.json` | Check `id`, `version`, `name` are non-empty strings |
| `Failed to parse command.toml` | TOML syntax error | Validate with `taplo lint` or an online TOML checker |
| `Lua script not found: greet.lua` | Wrong `script` filename in `command.toml` | Check spelling; extension `.lua` is appended automatically |
| `attempt to index a nil value (global 'jarvis')` | Sandbox issue or missing API | Confirm the API exists at your sandbox level |
| Plugin loads but command never fires | Phrases don't match well enough | Add more phrase variants; avoid very short phrases |

### 4.5 Iterate without restart

Scripts are loaded from disk on each execution — you can edit `.lua` files and trigger the command again without restarting Jarvis.

To reload `command.toml` changes: use **Settings → Reload Commands** in the GUI, or send `IpcAction::ReloadCommands` via WebSocket.

---

## Step 5 — Publish Checklist

Before opening a PR to contribute your plugin:

- [ ] `plugin.json` is present with all required fields (`id`, `version`, `name`, `description`, `author`)
- [ ] `id` is kebab-case, globally unique, no reserved prefix (`jarvis-`, `core-`)
- [ ] Startup log shows `Plugin loaded: <name> v<version> (id=<id>)`
- [ ] `cargo clippy -- -D warnings` passes
- [ ] `cargo test --package jarvis-core` passes (77 tests)
- [ ] No Fast Path violations — no LLM calls, no blocking HTTP in hot path
- [ ] `permissions` in `plugin.json` match actual usage (`network: true` if using `jarvis.http.*`, `processes: true` if using `jarvis.system.exec()`)
- [ ] Plugin does not write to `resources/` or `target/` at runtime
- [ ] If adding agents: uses Event Bus subscription pattern (see [`docs/plugin-contribution.md`](plugin-contribution.md))

> Full PR rules, rejection triggers, and API stability guarantees: [`docs/plugin-contribution.md`](plugin-contribution.md)

---

## What's Next

| Goal | Read |
|---|---|
| Full Lua API reference | [`docs/plugin.md`](plugin.md) |
| Contribution rules, PR checklist | [`docs/plugin-contribution.md`](plugin-contribution.md) |
| Sandbox levels and permission model | [`docs/plugin-sandbox.md`](plugin-sandbox.md) *(coming in v0.8.0)* |
| Plugin compatibility policy | [`docs/plugin-compat.md`](plugin-compat.md) *(coming in v0.8.0)* |
| Working examples to copy from | [`plugins/hello-world/`](../plugins/hello-world/), [`plugins/system-info/`](../plugins/system-info/), [`plugins/automation-stub/`](../plugins/automation-stub/) |

---

## Appendix — Real Plugin Examples

All three plugins in this repo are designed to be copied and adapted:

| Plugin | Pattern demonstrated | Sandbox |
|---|---|---|
| [`hello-world`](../plugins/hello-world/) | Slot extraction, `jarvis.system.notify`, `jarvis.audio.play_ok` | standard |
| [`system-info`](../plugins/system-info/) | `jarvis.sysinfo.cpu_usage()`, `jarvis.sysinfo.memory()` | standard |
| [`automation-stub`](../plugins/automation-stub/) | `jarvis.http.json()` (HTTP GET), `jarvis.system.exec()` (process spawn) | standard / full |
