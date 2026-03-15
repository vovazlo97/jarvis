# Contributing to Jarvis

Jarvis is a local AI automation OS built in Rust + Tauri. This document explains how to get a working dev environment, what the code rules are, and how the PR process works.

---

## Prerequisites

| Tool | Minimum version | Where to get it |
|---|---|---|
| Rust + Cargo | stable (1.75+) | https://rustup.rs/ |
| Node.js | 18+ | https://nodejs.org/ |
| Tauri CLI | v2 | `cargo install tauri-cli --version "^2"` |
| Visual Studio Build Tools | 2019+ with C++ workload | Required for MSVC toolchain on Windows |

Jarvis is **Windows-first**. Linux and macOS are partially supported (see CI limitations below). If you're on Linux, you can contribute to `jarvis-core` and `jarvis-cli` but not to the full audio pipeline yet.

---

## First-time Setup

```powershell
# Clone and enter the repo
git clone https://github.com/vovazlo97/jarvis
cd jarvis

# Run the setup script — downloads Vosk models and installs frontend deps
powershell -ExecutionPolicy Bypass -File setup.ps1
```

The setup script does four things:
1. Checks Rust and Node.js versions
2. Installs Tauri CLI if missing
3. Downloads Vosk speech models into `resources/vosk/` (~200 MB total)
4. Runs `npm install` inside `frontend/`

If you skip `setup.ps1`, the app will fail to build because `jarvis-gui`'s Tauri build script requires the Vosk model directories to exist.

---

## Building and Running

```bash
# Start the full GUI app (hot-reload on frontend changes)
cd crates/jarvis-gui
cargo tauri dev

# First build takes 5–15 minutes — Rust compiles all dependencies
```

```bash
# Run all tests (Windows — covers core + cli + app)
cargo test -p jarvis-core -p jarvis-cli -p jarvis-app

# Run only jarvis-core tests (works on Linux too)
cargo test -p jarvis-core --no-default-features

# Check formatting (must pass before commit)
cargo fmt --all --check

# Check linting (must pass before commit, zero warnings)
cargo clippy -p jarvis-core --no-default-features -- -D warnings
```

> **Why `--no-default-features` on Linux?** The `pv_recorder`, `rustpotter`, `kira`, and `rodio` crates depend on Windows DLLs or ALSA. `jarvis-core` compiles without them. `jarvis-app` and `jarvis-gui` are Windows-only for now.

---

## Project Layout

```
crates/
  jarvis-core/    # Core library: Event Bus, STT, intent, commands, scripts, models
  jarvis-app/     # Binary: Fast Path pipeline, Tauri backend commands
  jarvis-gui/     # Tauri app shell + Svelte frontend
  jarvis-cli/     # CLI interface for testing commands without the GUI
frontend/         # Svelte + TypeScript UI source
resources/
  commands/       # Bundled default command packs (TOML)
  scripts/        # Bundled default scripts (Lua)
  models/         # ONNX intent models (model.toml + binary)
  vosk/           # Vosk STT models (downloaded by setup.ps1, not in git)
docs/             # Architecture, plugin SDK, roadmap
.claude/          # AI agent skills and rules
```

### Three-layer architecture

Every piece of code belongs to exactly one layer:

| Layer | Crate | Talks to |
|---|---|---|
| GUI | `jarvis-gui` (Svelte + Tauri) | Tauri invoke commands, WebSocket IPC events |
| App | `jarvis-app` (fast_path.rs, app.rs) | Event Bus only |
| Core | `jarvis-core` | Internal modules via Event Bus |

The GUI never imports from `jarvis-core` directly. The App layer never calls GUI code. If you're unsure where something belongs, it probably belongs in `jarvis-core`.

---

## Fast Path Rules

The Fast Path is the real-time voice pipeline: wake-word → STT → intent → command → audio feedback. It lives in `crates/jarvis-app/src/fast_path.rs` and must complete in **<250ms P50, <400ms P95**.

**Hard rules — violations will block your PR:**

- No LLM API calls (not even locally via Ollama)
- No blocking HTTP or network I/O
- No heavy file I/O (config reads are fine; disk writes are not)
- No synchronous waits on external processes

If a feature needs an LLM or network call, it belongs in the Slow Path. Emit an Event Bus event from the Fast Path, subscribe from the Slow Path, return the result asynchronously.

---

## Event Bus Pattern

New features should subscribe to the Event Bus rather than modifying existing pipeline code:

```rust
let mut rx = eventbus::subscribe().unwrap();
tokio::spawn(async move {
    while let Ok(event) = rx.recv().await {
        // handle events here
    }
});
```

Do not add direct calls between modules. The Event Bus is the only inter-module communication channel.

---

## User Data Storage

Never write user data to `resources/` or `target/`. These directories are ephemeral (overwritten on build or git checkout).

| What | Where |
|---|---|
| User commands | `config::user_commands_dir()` → `APP_CONFIG_DIR/commands/` |
| User scripts | `config::user_scripts_dir()` → `APP_CONFIG_DIR/scripts/` |
| App settings | `APP_CONFIG_DIR/app.db` |

Bundled defaults in `resources/` are read-only and seeded to the user dir on first run.

---

## Commit Format

We use [Conventional Commits](https://www.conventionalcommits.org/). The scope tells reviewers where the change lives:

```
feat(core): add Event Bus subscription for plugin lifecycle
fix(fast-path): prevent blocking call in wake-word detection
refactor(intent): extract embedding classifier into separate module
docs(plugin): add Lua API reference for sysinfo
test(registry): add atomic write race condition test
chore(deps): update tokio to 1.44
perf(fast-path): reduce STT model load time by 40ms
```

Valid scopes: `core`, `app`, `gui`, `cli`, `fast-path`, `intent`, `registry`, `eventbus`, `plugin`, `scripts`, `models`, `ci`, `deps`, `docs`.

---

## Branch Naming

| Type | Pattern | Example |
|---|---|---|
| New feature | `feature/<module>-<description>` | `feature/intent-multilingual` |
| Bug fix | `fix/<issue-id>-<description>` | `fix/42-registry-deadlock` |
| Documentation | `docs/<description>` | `docs/update-plugin-api` |
| Refactor | `refactor/<module>-<description>` | `refactor/fast-path-boundary` |

Do not commit directly to `main`. All changes go through PRs.

---

## Pull Request Checklist

Before opening a PR, verify:

- [ ] `cargo fmt --all` passes with no changes
- [ ] `cargo clippy -p jarvis-core --no-default-features -- -D warnings` passes (zero warnings)
- [ ] `cargo test -p jarvis-core -p jarvis-cli -p jarvis-app` passes on Windows (or `cargo test -p jarvis-core --no-default-features` on Linux)
- [ ] If touching `fast_path.rs` or audio pipeline: no blocking I/O, no LLM calls, no network calls
- [ ] If adding a plugin: `plugin.json` is present and valid

---

## Reporting Issues

Use the issue templates in `.github/ISSUE_TEMPLATE/`. For bugs, include:
- OS and Rust version (`rustc --version`)
- Exact steps to reproduce
- The relevant section from the app log (logs appear in the terminal where `cargo tauri dev` runs)

For plugin ideas or new automation use cases, use the feature-request template.

---

## Questions

Open a GitHub Discussion or file an issue with the `question` label. Response time is best-effort — this is a side project.
