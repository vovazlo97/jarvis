# Plugin Submission Guide

## Prerequisites

- Plugin passes `check-jsonschema` against `.github/schemas/plugin.schema.json`
- Plugin has a public GitHub repository
- Plugin has a versioned GitHub Release with a ZIP artifact

## Steps

1. **Build your ZIP**
   ```
   cd plugins/your-plugin
   zip -r your-plugin-1.0.0.zip .
   ```

2. **Compute checksum**
   ```
   sha256sum your-plugin-1.0.0.zip
   ```

3. **Upload to GitHub Releases**
   Create a release tagged `v1.0.0` in your repo and attach the ZIP.

4. **Fork `vovazlo97/jarvis-marketplace`**
   Add your entry to `registry.json`:
   ```json
   {
     "id": "your-plugin",
     "name": "Your Plugin",
     "version": "1.0.0",
     "description": "What it does",
     "author": "your-github-username",
     "trust_level": "experimental",
     "download_url": "https://github.com/you/your-plugin/releases/download/v1.0.0/your-plugin-1.0.0.zip",
     "checksum_sha256": "<sha256 from step 2>",
     "tags": ["your", "tags"],
     "min_jarvis_version": "0.8.0",
     "homepage": "https://github.com/you/your-plugin",
     "published_at": "2026-03-15T00:00:00Z"
   }
   ```

5. **Open a Pull Request**
   CI will validate your entry against the JSON Schema. A maintainer will review
   and set the appropriate `trust_level`.

## Trust Level Assignment

New submissions start as `experimental`. See `docs/marketplace-trust.md`.
