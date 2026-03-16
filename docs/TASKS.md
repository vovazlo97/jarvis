# Jarvis Task Board

---

## ✅ Completed Phases (Archive)

### Phase A — Core Stabilization (v0.2.0) — DONE

- [x] TASK-000: Create .claude/ infrastructure + CLAUDE.md + MEMORY.md + TASKS.md
- [x] TASK-001: Implement Event Bus (tokio broadcast channels)
- [x] TASK-002: Refactor Command Registry with atomic writes
- [x] TASK-003: Define Plugin Manifest schema (plugin.json)
- [x] TASK-004: Define Agent Registry schema
- [x] TASK-005: Extract Fast Path boundary into separate module
- [x] TASK-006: Hot-reload команд и скриптов без перезапуска
- [x] TASK-007: Fast Path pipeline stabilization — LFS detection, model catalog `available` flag, intent fallback chain, slots normalization, `list_available_models` Tauri command (2026-03-14)
- [x] TASK-008: User data persistence — two-layer data model (bundled + user), `user_commands_dir()`/`user_scripts_dir()` in config.rs, `parse_commands_from_dirs()` + `parse_scripts_from_dirs()` merge, GUI CRUD writes to user layer, first-run seeding; 67 tests pass (2026-03-14)
  - [x] TASK-008-1: `user_commands_dir()` / `user_scripts_dir()` in config.rs
  - [x] TASK-008-2: `parse_commands_from_dirs()` merge in jarvis-core
  - [x] TASK-008-3: `parse_scripts_from_dirs()` merge in jarvis-core
  - [x] TASK-008-4: GUI commands CRUD → user dir + `seed_user_commands()`
  - [x] TASK-008-5: GUI scripts CRUD → user dir + graceful fallback in `parse_scripts()`

### Phase B — Documentation (v0.3.0) — DONE

- [x] TASK-009: Fix 40 `cargo clippy -D warnings` violations — MutexGuard across await, &PathBuf→&Path, derivable_impls, dead code, unused imports; commit dd67850 (2026-03-14)
- [x] TASK-010: Write architecture.md — crate map, Fast Path pipeline, Event Bus, Command Registry, Plugin System, Data Storage, Model Catalog, ADR summary (2026-03-14)
- [x] TASK-011: Write plugin.md — command packs, Lua scripts, full API reference, sandbox levels, plugin.json schema, agent registry, slots, hot-reload (2026-03-14)
- [x] TASK-012: Write sdk.md — WebSocket IPC protocol, Tauri invoke API, Rust crate integration, Event Bus, Command/Agent Registry, build commands (2026-03-14)
- [x] TASK-013: Create docs/roadmap.md — Phase A–E milestones, versioning, future Local AI section (2026-03-14)

### Phase C — Skills + MCP (v0.4.0) — DONE

- [x] TASK-020: Skill jarvis-architecture — load ADRs + Fast Path context before core changes (2026-03-14)
- [x] TASK-021: Skill jarvis-fast-path-guardian — enforce Fast Path invariants before audio/STT changes (2026-03-14)
- [x] TASK-022: Skill jarvis-doc-writer — update docs after feature implementation (2026-03-14)
- [x] TASK-023: Skill jarvis-commit-bot — generate conventional commit messages (2026-03-14)
- [x] TASK-024: Skill jarvis-plugin-scaffold — scaffold new plugin skeleton (2026-03-14)
- [x] TASK-025: Configure GitHub MCP server — `claude mcp add github-mcp -- npx -y @modelcontextprotocol/server-github` (2026-03-14)
- [x] TASK-026: Configure Filesystem MCP server — `claude mcp add filesystem -- npx -y @modelcontextprotocol/server-filesystem .` (2026-03-14)

### Phase D — GitOps (v0.5.0) — DONE*

- [x] TASK-030: GitHub Actions CI workflow — fmt, clippy, test-linux (ubuntu), test-windows; CI badge in README.md (2026-03-15)
- [x] TASK-031: Release workflow — push tag v*.*.* → Windows build → jarvis-windows-x64.zip → GitHub Release via softprops/action-gh-release@v2 (2026-03-15)
- [x] TASK-032: Branch protection documentation (.github/branch-protection.md) + CODEOWNERS (vovazlo97 owns all files) (2026-03-15)
- [x] TASK-033: Dependabot for Cargo.toml — weekly Monday, ignore pv_recorder + rustpotter forks, prefix chore(deps) (2026-03-15)
- [x] TASK-034: CHANGELOG.md — Keep a Changelog format, retrospective v0.1.0..v0.4.0 + Unreleased Phase D (2026-03-15)

> *Phase D implementation is complete. First real tag (v0.5.0) is cut as TASK-047 in Phase E1.

---

## 🎯 Current Sprint — Phase E1: OSS Foundations (v0.6.0)

**Goal:** Make the project viable for external contributors.

### Done

- [x] TASK-045: Clean up root floating files (INSTRUCTION.md, tsk.md, CLAUDE(не актуальный).md, Commands.md) (2026-03-15)
- [x] TASK-046: Sync versions everywhere — workspace Cargo.toml → 0.5.0, installer.iss → 0.5.0 (2026-03-15)

### In Progress

- [~] TASK-040: Resolve license inconsistency — README says CC BY-NC-SA 4.0, Cargo.toml says GPL-3.0-only (**BLOCKED — requires separate legal review; no license files changed until decision is made**)
- [x] TASK-041: Write CONTRIBUTING.md — dev setup (Rust 1.75+, Node 18+, Tauri CLI), coding standards, PR process, test requirements (2026-03-15)
- [x] TASK-042: Write CODE_OF_CONDUCT.md — Contributor Covenant v2.1 (2026-03-15)
- [x] TASK-043: Create .github/ISSUE_TEMPLATE/ — bug-report.yml, feature-request.yml, plugin-submission.yml (2026-03-15)
- [x] TASK-044: Create .github/pull_request_template.md — TASK-ID link, checklist (tests, docs, clippy, fmt) (2026-03-15)
- [x] TASK-047: Cut first real release — v0.5.3 released (2026-03-15)
  - Fixed release.yml: vite before svelte-check, Inno Setup installer, vosk download
  - Fixed installer.iss: jarvis-gui.exe + jarvis-app.exe both bundled, libpv_porcupine.dll added
  - Fixed pvrecorder crash: .library_path() override + updated libpv_recorder.dll (802KB→961KB)
  - Fixed version sync: Cargo.toml + tauri.conf.json + package.json + installer.iss all → 0.5.3
  - CI smoke test: size check + source file presence (no blocking Start-Process)
  - Releases v0.5.0, v0.5.1, v0.5.2 deleted; v0.5.3 is Latest

---

## 📋 Backlog — Phase E2: Quality & Testing Hardening (v0.7.0)

**Goal:** Turn "works on my machine" into "works and is measured."

- [x] TASK-050: Set up cargo-criterion benchmarks — command_registry, cosine_sim (intent), commands_hash; STT/wake-word deferred (require real audio hardware) (2026-03-15)
- [x] TASK-051: Write integration tests — Fast Path mock pipeline; pipeline_commands (9 tests, no-features) + pipeline_eventbus (7 tests, jarvis_app feature); covers event ordering, fuzzy lookup, hash consistency, channel capacity (2026-03-15)
- [x] TASK-052: Add Windows smoke test job in ci.yml — smoke-windows: release build + jarvis-app.exe size check (>1MB); test-windows split: unit tests debug + integration tests per-file with correct feature flags to avoid MSVC PDB LNK1318 (2026-03-15)
- [x] TASK-053: Structured startup logging — startup summary banner (intent backend, audio device, commands, scripts); GUI logging init moved before seeding; eprintln! replaced with info!/warn! (2026-03-15)
- [x] TASK-054: Add `cargo bench` step to ci.yml — bench job on ubuntu-latest, continue-on-error: true, uploads bench-results artifact; block after E2 baselines established (2026-03-15)

---

## 📋 Backlog — Phase E3: Plugin Ecosystem Bootstrap (v0.8.0)

**Goal:** Create a minimum viable plugin ecosystem — 3 real demo plugins + full SDK docs.

- [x] TASK-060: Create `/plugins/` directory structure and contribution conventions (2026-03-15)
- [x] TASK-061: Sample plugin: hello-world (Lua, simplest possible — greet by name) (2026-03-15)
- [x] TASK-062: Sample plugin: system-info (reports CPU/RAM via Lua sysinfo API) (2026-03-15)
- [x] TASK-063: Sample plugin: automation-stub (shows HTTP + process spawn pattern) (2026-03-15)
- [x] TASK-064: Write Plugin SDK tutorial (docs/plugin-tutorial.md — scaffold → test → publish checklist) (2026-03-15)
- [x] TASK-065: Document Plugin sandbox levels and permissions model (filesystem / network / processes) (2026-03-15)
- [x] TASK-066: Write Plugin compatibility policy (docs/plugin-compat.md — semver guarantees for plugin API) (2026-03-15)
- [x] TASK-067: Add plugin.json schema validation in CI — `.github/schemas/plugin.schema.json` (draft-07) + `validate-plugins` job in ci.yml using check-jsonschema (2026-03-15)

---

## ✅ Phase E4: Marketplace MVP (v0.9.0) — DONE

**Goal:** Minimal plugin registry + discovery mechanism.

- [x] TASK-070: Design plugin registry schema — flat array registry.json with schema_version, trust_level, checksum_sha256; design doc at docs/plans/2026-03-15-plugin-registry-schema-design.md (2026-03-15)
- [x] TASK-071: Create jarvis-marketplace repo structure — docs/marketplace/registry.json + README.md with 3 sample plugins (2026-03-15)
- [x] TASK-072: GUI: Marketplace tab — Svelte component with plugin cards, trust badges, install/installing/installed states, i18n (2026-03-15)
- [x] TASK-073: Implement plugin install from registry — fetch_marketplace + install_plugin + list_installed_plugins Tauri commands; download ZIP, verify SHA-256, extract to APP_CONFIG_DIR/plugins/, validate plugin.json (2026-03-15)
- [x] TASK-074: Plugin submission process docs — docs/marketplace-submission.md (2026-03-15)
- [x] TASK-075: Plugin trust model — docs/marketplace-trust.md; verified/community/experimental; maintainer-only assignment (2026-03-15)
- [x] TASK-076: i18n infrastructure — marketplace + nav keys added to en/ru/ua FTL files; Nav.svelte updated to use i18n (2026-03-15)

### Phase E4 Continuation — Marketplace wiring & UX (2026-03-16)

- [x] TASK-E4C-1: `uninstall_plugin(id)` Tauri command — removes APP_CONFIG_DIR/plugins/<id>/ (2026-03-16)
- [x] TASK-E4C-2: `install_plugin_from_zip(path)` Tauri command — reads local ZIP, extracts shared helper `extract_and_validate_zip` (2026-03-16)
- [x] TASK-E4C-3: `install_plugin_from_url(url, plugin_id)` Tauri command — async download + extract (2026-03-16)
- [x] TASK-E4C-4: Wire Marketplace frontend to real Tauri commands — replace mock data with invoke calls, real install/uninstall, loading/error states (2026-03-16)
- [x] TASK-E4C-5: MarketplaceCard `installing` prop — disabled state + "Installing…" label (2026-03-16)
- [x] TASK-E4C-6: ZIP + URL manual install UI — collapsible `<details>` section in Marketplace page (2026-03-16)
- [x] TASK-E4C-7: Compact nav — Scripts button added to Header, flex-shrink + responsive btn-text CSS (2026-03-16)
- [x] TASK-E4C-8: Register 3 new commands in main.rs invoke_handler (2026-03-16)
- [x] TASK-E4C-9: UI/UX — error toast (red), retry button on fetch failure, error detail display (2026-03-16)

---

## 📋 Backlog — Phase E5: Community & Growth (v1.0.0)

**Goal:** Public launch as a fully community-ready OSS project.

- [ ] TASK-080: Enable GitHub Discussions + set up community channels (Discord or Matrix) with welcome message
- [ ] TASK-081: Write GOVERNANCE.md — maintainers, decision process, major version policy
- [ ] TASK-082: Label taxonomy + good-first-issue tagging for onboarding new contributors
- [ ] TASK-083: Public roadmap — GitHub Projects board or pinned issue
- [ ] TASK-084: Launch plan — ProductHunt, Hacker News, Reddit r/rust + r/selfhosted
- [ ] TASK-085: v1.0.0 release with full announcement post

---

## ✅ Phase F1: Lua/Commands Production Quality — DONE (2026-03-16)

**Goal:** Production-grade Lua runtime, command validation, and test coverage.

- [x] TASK-F1-01: Fix 11 Lua/command bugs (sandbox hardening, timeout clamping, pattern validation)
- [x] TASK-F1-02: Write 15 integration tests for Lua engine, slots, and command execution
- [x] TASK-F1-03: Cargo clippy clean — all F1 code passes `-D warnings`

---

## 🎯 Current Sprint — Phase F1.5: Command Dispatcher

**Goal:** Add namespace routing (from command ID prefix) and priority tie-breaking to the dispatch pipeline.

- [ ] TASK-F15-01: Add `priority: u8` field to `JCommand` struct (range 0–255, backward compat via `#[serde(default)]`)
- [ ] TASK-F15-02: Create `crates/jarvis-core/src/dispatcher.rs` (~60 lines): `namespace_of()`, `DispatchRoute`, routing logic
- [ ] TASK-F15-03: Export `pub mod dispatcher` from `jarvis-core/src/lib.rs`
- [ ] TASK-F15-04: Update `commands::fetch_command()` — use priority as tie-breaker when fuzzy scores equal
- [ ] TASK-F15-05: Update `fast_path.rs::execute_command()` — call `dispatcher::route()` after command match
- [ ] TASK-F15-06: Update `docs/architecture.md` — Dispatcher section + updated pipeline diagram
- [ ] TASK-F15-07: Update `docs/plugin-authoring.md` — document namespace system and priority field
- [ ] TASK-F15-08: Write unit tests for `dispatcher::namespace_of()` and priority tie-breaking
- [ ] TASK-F15-09: `/jarvis-fast-path-guardian` → verify latency invariants preserved
- [ ] TASK-F15-10: `/jarvis-commit-bot` → commit with feat(dispatcher): scope

---

## ✅ Phase F2: Intent Pipeline Wiring — DONE (2026-03-16)

**Goal:** Connect confidence scores to dispatcher routing; verify GLiNER slots work end-to-end.

- [x] TASK-F2-01: Add `DISPATCHER_CONFIDENCE_THRESHOLD: f64 = 0.70` to `config.rs`
- [x] TASK-F2-02: Pass confidence from `intent::classify()` into `dispatcher::route()` in fast_path.rs
- [x] TASK-F2-03: Low-confidence path: `ConfidenceLevel` enum (High/Low/Unknown), warn log for Low
- [x] TASK-F2-04: Verify GLiNER toggle end-to-end: Settings UI → db_write → slots_backend → slots::init() → slots::extract() → Lua context.slots.* (code path confirmed, requires restart by design — OnceCell)
- [x] TASK-F2-06: `docs/architecture.md` already updated in F1.5 with confidence routing section
- [x] TASK-F2-07: Fast Path Guardian + clippy + 128 tests pass → committed `12952d1`

---

## ✅ Phase F3: LLM Agent Fallback (Slow Path) — DONE (2026-03-17)

**Goal:** When intent confidence < 0.70 AND fuzzy fails → async Ollama fallback via Event Bus.

**Invariant:** LLM calls ONLY in Slow Path. Fast Path publishes event and returns immediately.

- [x] TASK-F3-01: Add `CommandAmbiguous { text: String, confidence: f64 }` to `JarvisEvent` enum (2026-03-17)
- [x] TASK-F3-02: Add `LlmResponse { text: String }` to `IpcEvent` enum (2026-03-17)
- [x] TASK-F3-03: `crates/jarvis-app/src/llm.rs` — async Ollama HTTP client (reqwest, 30s timeout, graceful degraded) (2026-03-17)
- [x] TASK-F3-04: `mod llm` declared in `jarvis-app/src/main.rs` (2026-03-17)
- [x] TASK-F3-05: `fast_path.rs`: publish `CommandAmbiguous` when both intent+fuzzy fail → return false (2026-03-17)
- [x] TASK-F3-06: `main.rs`: Slow Path subscriber — `std::thread::spawn` + `rt.block_on` loop (2026-03-17)
- [x] TASK-F3-07: Subscriber: recv `CommandAmbiguous` → per-request `tokio::spawn` → `ollama_chat()` → `ipc::send(LlmResponse)` (2026-03-17)
- [~] TASK-F3-08: LLM toggle in Settings UI — deferred (Ollama auto-detected, no toggle needed for MVP)
- [x] TASK-F3-09: Frontend `ipc.ts` + `index.svelte`: handle `LlmResponse` → dismissible toast (10s auto-hide) (2026-03-17)
- [x] TASK-F3-10: ADR-016 in `docs/MEMORY.md` — LLM Slow Path with operational details (2026-03-17)
- [x] TASK-F3-11: ai-engineer audit → fixes applied → clippy clean → 134 tests pass (2026-03-17)
