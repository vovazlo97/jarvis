## What does this PR do?

<!-- One or two sentences. Link the related task or issue if applicable: fixes #123 / TASK-XXX -->

## CI checklist

- [ ] `cargo fmt --all` — no changes
- [ ] `cargo clippy -p jarvis-core --no-default-features -- -D warnings` — zero warnings
- [ ] Tests pass (`cargo test -p jarvis-core -p jarvis-cli -p jarvis-app` on Windows, or `cargo test -p jarvis-core --no-default-features` on Linux)

## If this touches the Fast Path (`fast_path.rs` or audio pipeline)

- [ ] No blocking I/O, no LLM calls, no network calls introduced
- [ ] Latency impact considered (<250ms P50 budget)

## If this adds or modifies a plugin

- [ ] `plugin.json` is present and valid

## If this changes observable behavior

- [ ] Relevant docs updated (`docs/architecture.md`, `docs/plugin.md`, or `docs/sdk.md`)
