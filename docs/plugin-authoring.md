# Plugin Authoring Guide — Intent-First Approach

> This guide focuses on writing plugins that use the **intent pipeline** instead of hardcoded phrases.
> For basic plugin structure, see `docs/plugin-tutorial.md`.
> For SDK reference, see `docs/sdk.md`.

---

## Why Intent Instead of Phrases?

Old approach (phrases only):
```toml
[commands.phrases]
ru = ["открой браузер", "запусти браузер", "браузер"]
en = ["open browser", "launch browser", "start browser"]
```

Intent-first approach:
```toml
[commands.phrases]
ru = ["открой браузер"]
en = ["open browser"]
# The EmbeddingClassifier generalizes to variants automatically.
# "запусти хром", "покажи интернет" → all route to open_browser
```

The `EmbeddingClassifier` embeds your phrases and computes cosine similarity at runtime.
You only need **1–3 representative phrases** per language — not exhaustive lists.

---

## Namespace System (ADR-015)

Command IDs use dot-notation to encode namespace:

| ID pattern | Namespace | Use case |
|---|---|---|
| `system.open_browser` | `system` | Built-in system commands |
| `plugin.myplugin.greet` | `plugin` | Your plugin's commands |
| `open_browser` | `default` | Legacy / backward compat |

### Recommended naming for plugins

```toml
[[commands]]
id = "plugin.hello-world.greet"     # namespace = "plugin"
type = "lua"
script = "greet.lua"
```

Rules:
- Use `plugin.<your-plugin-id>.<command-name>` format
- `<your-plugin-id>` must match the `id` field in your `plugin.json`
- Only lowercase letters, digits, and hyphens

---

## Priority Field

`priority: u32` (default = 0) is a tie-breaker when two commands match with equal fuzzy score.

```toml
[[commands]]
id = "plugin.myplugin.weather"
type = "lua"
script = "weather.lua"
priority = 20        # preferred over default commands (priority=0)
                     # but loses to system commands (priority=100)
```

| Priority range | Recommended for |
|---|---|
| `0` | Default / legacy commands |
| `10–50` | Plugin commands |
| `100` | System / built-in commands |

---

## GLiNER Slots — Named Entity Extraction

Slots let your command extract parameters from the voice phrase without regex.

### Example: weather command with city slot

```toml
[[commands]]
id = "plugin.weather.get"
type = "lua"
script = "weather.lua"
sandbox = "standard"
timeout = 5000

[commands.phrases]
ru = ["какая погода в Москве", "погода в городе"]
en = ["what's the weather in London", "weather forecast for city"]

[commands.slots.city]
entity = "city name"          # GLiNER entity label — describes the slot
context = ["в", "в городе", "in", "for"]   # optional context hints
```

### Accessing slots in Lua

```lua
-- weather.lua
local city = jarvis.context.slots.city
if city then
    jarvis.log("info", "Getting weather for: " .. city)
    -- jarvis.http.get("https://.../" .. city)
else
    jarvis.log("warn", "No city slot extracted")
end
```

### GLiNER requirements

- GLiNER must be enabled in Settings → Slots backend
- The ONNX model must be downloaded (not a Git LFS pointer)
- If disabled: `jarvis.context.slots` will be an empty table (safe to check with `if slot then`)

### Slot value types

| Lua access | Type | Example |
|---|---|---|
| `jarvis.context.slots.city` | `string` | `"Москва"` |
| `jarvis.context.slots.count` | `number` | `3` |
| `jarvis.context.slots.missing` | `nil` | slot not found |

---

## Complete Plugin Example

File structure:
```
plugins/
└── my-weather/
    ├── plugin.json
    └── commands/
        └── weather/
            ├── command.toml
            └── script.lua
```

**plugin.json:**
```json
{
  "id": "my-weather",
  "version": "1.0.0",
  "name": "My Weather Plugin",
  "description": "Get weather forecasts by voice",
  "author": "your-username",
  "commands": ["plugin.my-weather.get"],
  "agents": [],
  "capabilities": ["web-api"],
  "permissions": {
    "filesystem": false,
    "network": true,
    "processes": false
  },
  "endpoint": null,
  "signature": null
}
```

**command.toml:**
```toml
[[commands]]
id = "plugin.my-weather.get"
type = "lua"
script = "script.lua"
sandbox = "standard"
timeout = 8000
priority = 20

[commands.phrases]
ru = ["какая погода в Москве"]
en = ["what's the weather in London"]

[commands.sounds]
ru = ["ok1", "ok2"]
en = ["ok1", "ok2"]

[commands.slots.city]
entity = "city name"
context = ["в", "in", "for"]
```

**script.lua:**
```lua
local city = jarvis.context.slots.city or "Moscow"
jarvis.log("info", "Weather request for: " .. city)

-- HTTP request (standard sandbox)
local ok, result = pcall(function()
    return jarvis.http.get("https://wttr.in/" .. city .. "?format=3")
end)

if ok and result then
    jarvis.log("info", "Weather: " .. result)
else
    jarvis.log("warn", "Could not fetch weather")
end

return { chain = false }
```

---

## Intent Pipeline — How Confidence Works

When you say a phrase, Jarvis runs:

```
phrase → EmbeddingClassifier → (command_id, confidence: 0.0..1.0)
```

| Confidence | Behavior |
|---|---|
| ≥ 0.80 | Direct dispatch (high confidence) |
| 0.70–0.80 | Dispatch with warn log |
| < 0.70 | Fuzzy fallback → if fails: LLM fallback (F3) |

**Tips for better confidence:**
- Provide phrases that clearly represent the command's intent
- Avoid very short phrases (< 3 words) — they're ambiguous
- For multilingual commands, provide at least 1–2 phrases per language
- The classifier generalizes well — you don't need every possible phrasing

---

## Testing Your Plugin

```bash
# Validate plugin.json schema
npx check-jsonschema --schemafile .github/schemas/plugin.schema.json \
  plugins/my-weather/plugin.json

# Run Jarvis in dev mode, say your phrase
# Check logs for: "Intent recognized: plugin.my-weather.get (confidence: 0.8x)"

# Test Lua script directly (dev mode)
cargo run --package jarvis-cli -- run-script plugins/my-weather/commands/weather/script.lua
```

---

## Publishing to the Marketplace

See `docs/marketplace-submission.md` for the full submission process.

Quick checklist:
- [ ] `plugin.json` validates against schema
- [ ] All command IDs use `plugin.<id>.*` namespace
- [ ] Lua scripts tested with `standard` sandbox (or justified `full`)
- [ ] `network: true` only if actually making HTTP requests
- [ ] At least 1 phrase per supported language
- [ ] `README.md` in plugin folder with usage examples
