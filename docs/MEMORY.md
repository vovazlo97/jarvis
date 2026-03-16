# Jarvis Project Memory

## Architectural Decisions (ADR)

| # | Decision | Rationale | Date |
|---|---|---|---|
| ADR-001 | Event Bus via tokio broadcast | Decoupling modules, async-first | 2026-03-13 |
| ADR-002 | Fast Path: NO LLM calls | Latency guarantee <250ms | 2026-03-13 |
| ADR-003 | Plugin Manifest required | Standardized plugin lifecycle | 2026-03-13 |
| ADR-004 | Scripts via live disk reads | No stale cache, instant delete takes effect | 2026-03-08 |
| ADR-005 | Hot-reload via IpcAction::ReloadCommands | Existing WebSocket IPC path used — no new Event Bus events needed; scripts virtual cmds merged into intent reinit; EmbeddingClassifier supports hot-swap via RwLock | 2026-03-14 |
| ADR-006 | Fast Path lives in fast_path.rs module | Clear latency boundary; all <250ms code is auditable in one module with hard-constraint doc block | 2026-03-14 |
| ADR-007 | Model catalog filters Git LFS pointers at scan time | Prevents ONNX parse crash at runtime; `available: bool` propagated to GUI via `list_available_models` Tauri command | 2026-03-14 |
| ADR-008 | Intent EmbeddingClassifier falls back to all-MiniLM-L6-v2 | Multilingual model may be LFS pointer (not downloaded); English fallback always present as real binary | 2026-03-14 |
| ADR-009 | slots_backend normalized case-insensitively | Settings file stores "None" (capital N); GLiNER loader was triggered incorrectly; normalize early in init() | 2026-03-14 |
| ADR-010 | User data in app_data_dir(), NEVER in resources/ | Two-layer model: bundled (read-only, git) + user (persistent, %APPDATA%\com.priler.jarvis\); merged at startup, user wins; GUI CRUD writes only to user layer; first-run seeding copies bundled defaults | 2026-03-14 |
| ADR-011 | Linux CI scope: jarvis-core + jarvis-cli --no-default-features only | pv_recorder, rustpotter, kira, rodio require Windows DLLs or ALSA; jarvis-app and jarvis-gui excluded from Linux CI; Windows CI covers full workspace; Phase E target: abstract audio layer for cross-platform | 2026-03-15 |
| ADR-012 | pvrecorder DLL loaded via explicit .library_path() pointing to exe dir | pv_recorder crate bakes compile-time OUT_DIR into binary via env!("OUT_DIR"); this path doesn't exist after installation; fix: PvRecorderBuilder::new().library_path(&APP_DIR.join("libpv_recorder.dll")); lib/windows/amd64/libpv_recorder.dll must match crate version; CI always overrides with crate build artifact | 2026-03-15 |
| ADR-013 | Release version bumped in 4 files simultaneously | Cargo.toml [workspace.package], installer.iss #define MyAppVersion, tauri.conf.json "version", frontend/package.json "version"; installer.iss CI value overridden by /DMyAppVersion= but fallback must match; automated check absent — manual discipline required per release | 2026-03-15 |
| ADR-014 | Plugin directory at project root `plugins/`, scanned at startup via `manifest::scan_plugins_dir()` | Plugins loaded before audio/intent init; non-fatal (invalid manifests skipped with WARN); contribution conventions in `docs/plugin-contribution.md`; plugin.json schema stable from v0.8.0 | 2026-03-15 |
| ADR-015 | Namespace encoded in command ID via dot-prefix (`system.open_browser`, `plugin.hello.greet`) | Backward compatible — IDs without dot get namespace "default"; enables namespace-aware routing and conflict resolution; `dispatcher::namespace_of(id)` extracts prefix | 2026-03-16 |
| ADR-016 | LLM fallback via Slow Path Event Bus only | Fast Path publishes `CommandAmbiguous { text, confidence }` and returns false (Idle) immediately; Slow Path: `std::thread::spawn` → `rt.block_on` loop → per-request `tokio::spawn` so loop stays live during 30s Ollama timeout; calls `localhost:11434/api/chat`; sends `IpcEvent::LlmResponse`; lag handled with WARN; no startup ping (Ollama is optional); GUI shows dismissible toast (10s) | 2026-03-16 |

## Current State

- **Version:** 0.6.0 (F1 → F1.5 → F2 → F3 complete)
- **Active branch:** feature/core-stabilization-v0.6.0
- **Phase:** F1–F3 done → next: Phase E5 Community (v1.0.0) or F4 TBD
- **Last milestone:** Phase F3 done (2026-03-17) — LLM Slow Path async: JarvisEvent::CommandAmbiguous, Ollama HTTP client (jarvis-app/src/llm.rs), per-request tokio::spawn subscriber, IpcEvent::LlmResponse, GUI toast. 134 tests pass, clippy clean.

## Known Issues & Technical Debt

| Task | Issue | Notes | Status |
|---|---|---|---|
| ~~TASK-006~~ | ~~Hot-reload не работает~~ | Root cause найден: intent::reinit() silently skipped embedding backend | Закрыт |
| ~~TASK-009~~ | ~~`cargo clippy -D warnings` fails — 40 violations~~ | Исправлено: MutexGuard await, &PathBuf→&Path, derivable_impls, dead code; commit dd67850 | Закрыт |
| TASK-040 | License inconsistency — LICENSE.txt = CC BY-NC-SA 4.0, Cargo.toml = GPL-3.0-only | Лицензия не изменяется до отдельного юридического решения. TASK-040 заблокирована. | Blocked |

## Key Contacts & Context

- **Repo owner:** vovazlo97
- **Original fork:** Priler/jarvis
- **Goal:** 100K GitHub stars — open plugin marketplace + AI automation OS
- **Stack:** Rust 1.75+ / Tauri / Vosk / Vite+Svelte+TS
