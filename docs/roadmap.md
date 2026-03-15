# Jarvis Roadmap

> Goal: 100K GitHub stars — open plugin marketplace + offline AI automation OS.

---

## Vision

Jarvis is a **100% offline, privacy-first** voice assistant and automation platform for power users. No cloud subscriptions, no telemetry, no vendor lock-in. Everything runs locally on your machine.

Long-term pillars:
1. **Fast, reliable voice control** — <250ms P50 end-to-end
2. **Open plugin marketplace** — community-driven command packs and agents
3. **Local AI** — LLM-powered Slow Path for complex automation, no cloud required
4. **Cross-platform** — Windows first, Linux and macOS next

---

## Phase A — Core Stabilization ✅ `v0.2.0`

**Status: Complete (2026-03-14)**

Establish a solid, tested foundation before building features on top.

| Task | Status |
|---|---|
| Event Bus (tokio broadcast) | ✅ Done |
| Command Registry (atomic RwLock) | ✅ Done |
| Plugin Manifest schema (plugin.json) | ✅ Done |
| Agent Registry | ✅ Done |
| Fast Path boundary module | ✅ Done |
| Hot-reload (commands + scripts, no restart) | ✅ Done |
| Fast Path pipeline stabilization (LFS guard, model catalog, intent fallback) | ✅ Done |
| User data persistence (two-layer model, APP_CONFIG_DIR) | ✅ Done |
| Clippy gate (-D warnings): 0 violations | ✅ Done |

---

## Phase B — Documentation ✅ `v0.3.0`

**Status: Complete (2026-03-14)**

Write the docs that make Jarvis approachable for contributors and plugin authors.

| Task | Status |
|---|---|
| `docs/architecture.md` — system design, ADRs, crate map | ✅ Done |
| `docs/plugin.md` — command packs, Lua scripts, Lua API, plugin.json | ✅ Done |
| `docs/sdk.md` — WebSocket IPC, Tauri invoke, Rust crate API | ✅ Done |
| `docs/roadmap.md` — this file | ✅ Done |

---

## Phase C — Skills + MCP ✅ `v0.4.0`

**Status: Complete (2026-03-14)**

Give Claude Code (and future agents) structured, reusable skills for working on the Jarvis codebase.

| Task | Status |
|---|---|
| Skill: `jarvis-architecture` — Load ADRs and architecture context before core changes | ✅ Done |
| Skill: `jarvis-fast-path-guardian` — Enforce Fast Path constraints before audio/STT changes | ✅ Done |
| Skill: `jarvis-doc-writer` — Update docs after feature implementation | ✅ Done |
| Skill: `jarvis-commit-bot` — Generate conventional commit messages | ✅ Done |
| Skill: `jarvis-plugin-scaffold` — Scaffold new plugin skeleton | ✅ Done |
| MCP: GitHub server | ✅ Done |
| MCP: Filesystem server | ✅ Done |

---

## Phase D — GitOps ✅ `v0.5.0`

**Status: Complete (2026-03-15)**

Automate the development workflow: CI/CD, automated releases, changelog generation.

| Task | Status |
|---|---|
| GitHub Actions CI (fmt + clippy + test-linux + test-windows) | ✅ Done |
| Release workflow (push tag v*.*.* → Windows build → GitHub Release) | ✅ Done |
| CHANGELOG.md (Keep a Changelog format, retrospective v0.1.0–v0.4.0) | ✅ Done |
| Branch protection documentation + CODEOWNERS | ✅ Done |
| Dependabot (Cargo, weekly, conventional prefix) | ✅ Done |

> **Note:** Release workflow is written and tested. First real tag (`v0.5.0`) is cut as part of TASK-047 in Phase E1.

---

## Phase E1 — OSS Foundations `v0.6.0`

**Status: Current Sprint**

Make the project viable for external contributors. No one can contribute to a project without CONTRIBUTING.md, with a license conflict, and with version chaos.

**Definition of Done:**
- Any developer can set up a dev environment in 15 minutes (following CONTRIBUTING.md)
- Any person can open an issue or PR and get a clear, structured process
- License is consistent and unambiguous across all files
- Floating/stale files removed from root
- All version references synchronized (workspace, installer, CHANGELOG)
- First real GitHub Release cut via release.yml

| Task | Description | Status |
|---|---|---|
| TASK-040 | Resolve license inconsistency (CC vs GPL — choose GPL-3.0-only everywhere) | ⬜ |
| TASK-041 | Write CONTRIBUTING.md (dev setup, coding standards, PR process, test requirements) | ⬜ |
| TASK-042 | Write CODE_OF_CONDUCT.md (Contributor Covenant) | ⬜ |
| TASK-043 | Create .github/ISSUE_TEMPLATE/ (bug-report.yml, feature-request.yml, plugin-submission.yml) | ⬜ |
| TASK-044 | Create .github/pull_request_template.md with TASK-ID checklist | ⬜ |
| TASK-045 | Clean up root floating files (INSTRUCTION.md, tsk.md, CLAUDE(не актуальный).md, Commands.md) | ✅ Done |
| TASK-046 | Sync versions everywhere (workspace Cargo.toml → 0.5.0, installer.iss → 0.5.0, CHANGELOG) | ✅ Done |
| TASK-047 | Cut first real release — tag v0.5.0 → release.yml → artifact in GitHub Releases | ⬜ |

---

## Phase E2 — Quality & Testing Hardening `v0.7.0`

**Status: Backlog**

Turn "works on my machine" into "works and is measured." Performance contracts are documented but not verified. 4 tests for the entire project is not acceptable for a product with a <250ms latency guarantee.

**Definition of Done:**
- `cargo bench fast_path` is a real command that outputs numbers
- CI runs a smoke test on Windows (not just unit tests)
- Integration tests cover the Fast Path pipeline end-to-end
- All performance contracts in CLAUDE.md are real (measured, not declarative)

| Task | Description |
|---|---|
| TASK-050 | Set up cargo-criterion benchmarks (fast_path P50, stt, intent) |
| TASK-051 | Write integration tests — Fast Path mock pipeline (mock audio → command executed) |
| TASK-052 | Add Windows smoke test job in ci.yml |
| TASK-053 | Structured startup logging (model load, intent backend, audio device info) |
| TASK-054 | Add `cargo bench` step to ci.yml (informational, non-blocking initially) |

---

## Phase E3 — Plugin Ecosystem Bootstrap `v0.8.0`

**Status: Backlog**

A marketplace without plugins is an empty store. Need at least 3 working demo plugins, complete Plugin SDK documentation, and a clear compatibility policy before community can contribute plugins.

**Definition of Done:**
- Any Rust/Lua developer can create a plugin in 30 minutes following the tutorial
- 3 demo plugins in `/plugins/` with full documentation
- Plugin sandbox levels documented and enforced
- Plugin compatibility policy published (semver guarantees for plugin API)

| Task | Description |
|---|---|
| TASK-060 | Create `/plugins/` directory structure and conventions |
| TASK-061 | Sample plugin: hello-world (Lua, simplest possible) |
| TASK-062 | Sample plugin: system-info (reports CPU/RAM via Lua API) |
| TASK-063 | Sample plugin: automation-stub (shows HTTP + process pattern) |
| TASK-064 | Write Plugin SDK tutorial (docs/plugin-tutorial.md, end-to-end: scaffold → test → publish) |
| TASK-065 | Document Plugin sandbox levels and permissions model |
| TASK-066 | Write Plugin compatibility policy (docs/plugin-compat.md) |
| TASK-067 | Add plugin.json schema validation in CI |

---

## Phase E4 — Marketplace MVP `v0.9.0`

**Status: Backlog**

Plugin marketplace is the central pillar of the vision. Even an MVP must allow: find a plugin, install it, update it.

**Definition of Done:**
- Plugin registry exists (JSON file, GitHub-hosted)
- GUI has a Marketplace tab (browse + install)
- Plugin submission process documented (PR to registry repo)
- Basic trust model: verified / community / experimental

| Task | Description |
|---|---|
| TASK-070 | Design plugin registry schema (JSON format, GitHub-hosted) |
| TASK-071 | Create `jarvis-marketplace` registry repo |
| TASK-072 | GUI: Marketplace tab (browse / 1-click install) |
| TASK-073 | Implement plugin install from registry (download + validate + activate) |
| TASK-074 | Plugin submission process (docs + PR template for registry repo) |
| TASK-075 | Plugin trust model (verified / community / experimental levels) |
| TASK-076 | i18n infrastructure (Fluent already in deps — expose to GUI) |

---

## Phase E5 — Community & Growth `v1.0.0`

**Status: Backlog**

100K stars = community product. Need governance, a maintenance model, and growth mechanics.

**Definition of Done:**
- Any developer can find the project, understand it, and contribute within one day
- Maintenance model is clear (ownership, response times, versioning policy)
- Community channels are active
- v1.0.0 release cut with full public announcement

| Task | Description |
|---|---|
| TASK-080 | Enable GitHub Discussions + set up community channels (Discord or Matrix) |
| TASK-081 | Write GOVERNANCE.md (maintainers, decision process, versioning policy) |
| TASK-082 | Label taxonomy + good-first-issue tagging for onboarding |
| TASK-083 | Public roadmap (GitHub Projects board or pinned issue) |
| TASK-084 | Launch plan (ProductHunt, HN, Reddit r/rust r/selfhosted) |
| TASK-085 | v1.0.0 release with full announcement |

---

## Future — Local AI (Slow Path) `post-v1.0`

| Feature | Notes |
|---|---|
| Companion LLM | Local Ollama / llama.cpp integration for natural language automation |
| Agent orchestration | Route complex requests through Agent Registry to LLM-backed agents |
| Slot extraction improvements | GLiNER or LLM-based NER as alternative to current template matching |
| Multilingual STT | Better language support beyond Russian (Vosk multilingual models) |
| Custom wake words | User-trainable wake word via Rustpotter |

**Hard constraint**: LLM calls are **Slow Path only**. Fast Path (<250ms) will never call an LLM.

---

## Versioning

| Version | Phase | Description |
|---|---|---|
| v0.1.x | Bootstrap | Initial fork + infrastructure |
| v0.2.0 | Phase A | Core Stabilization complete |
| v0.3.0 | Phase B | Documentation complete |
| v0.4.0 | Phase C | Skills + MCP complete |
| v0.5.0 | Phase D | GitOps complete |
| v0.6.0 | Phase E1 | OSS Foundations complete |
| v0.7.0 | Phase E2 | Quality & Testing Hardening complete |
| v0.8.0 | Phase E3 | Plugin Ecosystem Bootstrap complete |
| v0.9.0 | Phase E4 | Marketplace MVP complete |
| v1.0.0 | Phase E5 | Community-ready, marketplace launched |

---

## Contributing

See `docs/plugin.md` to start building command packs and scripts.
See `docs/sdk.md` for IPC and Rust crate integration.
See `docs/architecture.md` for system design context.
See `CONTRIBUTING.md` for dev setup, coding standards, and PR process.
See `CLAUDE.md` for AI agent routing and project conventions.
