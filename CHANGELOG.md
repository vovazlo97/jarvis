# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [Unreleased]

---

## [0.6.0] — 2026-03-17

### Added — Phase F1: Lua/Commands Production Quality
- Lua sandbox production hardening: timeout enforcement, `jarvis.fs` path escape guard, state persistence via command-scoped JSON
- 4 Lua engine unit tests: minimal sandbox, state persistence, timeout, FS escape

### Added — Phase E4: Plugin Marketplace MVP
- `fetch_marketplace` + `install_plugin` Tauri commands for plugin catalog browsing and install
- Marketplace UI tab with plugin cards, trust badges, and install controls
- Marketplace degraded mode: graceful fallback when registry is unreachable
- Plugin lifecycle management: enable/disable/uninstall/install from ZIP or URL

### Added — Phase F1.5: Command Dispatcher (ADR-015)
- `dispatcher` module (`jarvis-core`): `namespace_of(id)` extracts dot-prefix namespace; `DispatchRoute` struct
- `JCommand.priority: u8` (default = 0) — tie-breaker when two commands share equal fuzzy score
- Namespace encoding: `system.open_browser` → namespace `system`; IDs without dot → namespace `default` (backward compatible)
- `dispatcher::route()` replaces inline routing in `fast_path.rs` — zero-cost reorganization, no new I/O

### Added — Phase F2: Intent Pipeline Wiring
- `DISPATCHER_CONFIDENCE_THRESHOLD = 0.70` in `config.rs`
- Confidence routing in Fast Path: ≥0.80 direct dispatch, 0.70–0.80 dispatch with warn log, <0.70 → fuzzy fallback

### Added — Phase F3: LLM Slow Path Fallback (ADR-016)
- `JarvisEvent::CommandAmbiguous { text, confidence }` — published by Fast Path when both intent and fuzzy fail
- `IpcEvent::LlmResponse { text }` — sent to GUI after Ollama responds
- `llm.rs` in `jarvis-app`: async Ollama HTTP client (`localhost:11434/api/chat`), 30s timeout, graceful degraded (unavailable Ollama → warn log, no crash)
- Slow Path LLM subscriber in `main.rs`: `std::thread::spawn` loop + per-request `tokio::spawn` so 30s Ollama calls never block the event loop
- `llmResponse` Svelte store + dismissible toast in GUI (10s auto-hide, manual close)
- Fast Path latency invariant fully preserved — zero wait for LLM response

### Fixed
- 7 `cargo clippy --all-targets` warnings: `items_after_test_module` (×4 files), `clone_on_copy`, `module_inception`, `bool_assert_comparison`

### Documentation
- ADR-015 (Namespace via ID prefix) in `docs/MEMORY.md`
- ADR-016 (LLM Slow Path fallback, operational details) in `docs/MEMORY.md`
- `docs/architecture.md` — Dispatcher section, LLM Slow Path section, Event Bus `CommandAmbiguous` variant
- `docs/plugin-authoring.md` — namespace system, priority field, GLiNER slots

---

## [0.5.0] — 2026-03-15

### Added — Phase D: GitOps
- GitHub Actions CI workflow (`fmt`, `clippy`, `test-linux`, `test-windows`)
- GitHub Actions release workflow (Windows binary + ZIP artifact on tag push)
- Dependabot configuration for weekly Cargo dependency updates
- Branch protection rules documentation (`.github/branch-protection.md`)
- `CODEOWNERS` file assigning @vovazlo97 as owner of all files
- `CHANGELOG.md` (this file)
- CI status badge in `README.md`

### Added — Phase E1: OSS Foundations (partial)
- `CONTRIBUTING.md` — dev setup, build commands, Fast Path rules, commit format, PR checklist
- `CODE_OF_CONDUCT.md` — Contributor Covenant v2.1 reference + enforcement contact
- `.github/ISSUE_TEMPLATE/` — bug-report, feature-request, plugin-submission templates + config.yml
- `.github/pull_request_template.md` — CI checklist with conditional Fast Path / plugin gates
- Cleaned up stale root files (`INSTRUCTION.md`, `tsk.md`, `Commands.md`)
- Version synchronized to 0.5.0 across workspace `Cargo.toml` and `installer.iss`

---

## [0.4.0] — 2026-03-14

### Phase C: Skills + MCP

### Added
- Project skill `jarvis-architecture` — loads ADRs and Fast Path context before any core change
- Project skill `jarvis-fast-path-guardian` — enforces Fast Path <250ms invariants before audio/STT changes
- Project skill `jarvis-doc-writer` — triggers docs update after feature implementation
- Project skill `jarvis-commit-bot` — generates Conventional Commit messages before every commit
- Project skill `jarvis-plugin-scaffold` — scaffolds new plugin skeleton with correct manifest
- Rules files: `.claude/rules/fast-path.md`, `.claude/rules/git-workflow.md`, `.claude/rules/plugins.md`
- GitHub MCP server and Filesystem MCP server configured in `.claude.json`
- Project roadmap (`docs/roadmap.md`) with Phase A–E milestones and versioning plan

---

## [0.3.0] — 2026-03-14

### Phase B: Documentation

### Added
- `docs/architecture.md` — crate map, Fast Path pipeline, Event Bus, Command Registry, Plugin System, Data Storage, Model Catalog, ADR summary
- `docs/plugin.md` — command packs, Lua scripts, full API reference, sandbox levels, `plugin.json` schema, agent registry, slots, hot-reload
- `docs/sdk.md` — WebSocket IPC protocol, Tauri invoke API, Rust crate integration, Event Bus, Command/Agent Registry, build commands

### Fixed
- 40 `cargo clippy -D warnings` violations: MutexGuard across await, `&PathBuf`→`&Path`, `derivable_impls`, dead code, unused imports (commit `dd67850`)

---

## [0.2.0] — 2026-03-14

### Phase A: Core Stabilization

### Added
- Event Bus via `tokio::broadcast` channels — decoupled async communication between modules (ADR-001)
- Command Registry with atomic `RwLock`-based reads/writes
- Plugin Manifest schema (`plugin.json`) — standardized plugin lifecycle definition (ADR-003)
- Agent Registry schema for automation agents
- Fast Path boundary module (`fast_path.rs`) — all <250ms code isolated and auditable (ADR-006)
- Hot-reload of commands and scripts without restart via `IpcAction::ReloadCommands` (ADR-005)
- Model catalog `available` flag — Git LFS pointers auto-excluded at scan time (ADR-007)
- Intent EmbeddingClassifier fallback to `all-MiniLM-L6-v2` when multilingual model unavailable (ADR-008)
- `slots_backend` case-insensitive normalization to prevent GLiNER mis-trigger (ADR-009)
- Two-layer user data model: bundled (read-only, git) + user (`%APPDATA%\com.priler.jarvis\`) (ADR-010)
  - `user_commands_dir()` / `user_scripts_dir()` in `config.rs`
  - `parse_commands_from_dirs()` + `parse_scripts_from_dirs()` merge at startup
  - GUI CRUD writes to user layer; first-run seeding copies bundled defaults
- `list_available_models` Tauri command — GUI reads model catalog dynamically
- AssistantState enum and `StateChanged` IPC events at all state transitions
- Wake-word Idle-only guarantee with regression tests
- Audio echo drain after command execution to restore wake-word sensitivity

### Fixed
- Script intent hijacking — strict confidence threshold enforcement
- Relative sound paths resolved against `SOUND_DIR`
- Audio state reset and stale frame drain after command execution

---

## [0.1.0] — 2026-03-08

### Bootstrap

### Added
- Initial public release — Commands & Scripts system (fork of [Priler/jarvis](https://github.com/Priler/jarvis))
- Commands GUI: create, edit, delete voice commands through a visual interface
- Scripts Engine: chain multiple commands into sequential or parallel workflows
- Voice-activated workflows: trigger any script with a spoken phrase or regex pattern
- Sound Manager: browse, import and preview voice pack sounds from Settings
- Vosk-based offline Speech-to-Text (Russian, English, Ukrainian models)
- fastembed intent classification (`all-MiniLM-L6-v2`)
- Rustpotter wake-word detection
- Two-process architecture: `jarvis-app` (voice engine) + `jarvis-gui` (Tauri configuration window)
- WebSocket IPC between backend and GUI
- `setup.ps1` one-command setup script

---

[Unreleased]: https://github.com/vovazlo97/jarvis/compare/v0.6.0...HEAD
[0.6.0]: https://github.com/vovazlo97/jarvis/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/vovazlo97/jarvis/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/vovazlo97/jarvis/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/vovazlo97/jarvis/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/vovazlo97/jarvis/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/vovazlo97/jarvis/releases/tag/v0.1.0
