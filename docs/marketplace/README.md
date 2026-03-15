# Jarvis Marketplace — Registry Reference

This directory contains the reference copy of `registry.json`.
The live registry will be hosted at (planned separate repo):
`https://raw.githubusercontent.com/vovazlo97/jarvis-marketplace/main/registry.json`

## Adding a Plugin

1. Build your plugin ZIP (must contain `plugin.json` at root)
2. Upload to a GitHub Release in your repo
3. Compute `sha256sum your-plugin-1.0.0.zip`
4. Open a PR adding your entry to `registry.json`
5. CI validates the entry against `.github/schemas/plugin.schema.json`

See `docs/marketplace-submission.md` for full instructions (coming in v0.9.0).
