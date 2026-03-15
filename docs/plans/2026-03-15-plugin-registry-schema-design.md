# Plugin Registry Schema Design

**Date:** 2026-03-15
**Phase:** E4 — Marketplace MVP (v0.9.0)
**Tasks:** TASK-070, TASK-071

---

## Decisions

| Decision | Choice | Rationale |
|---|---|---|
| Distribution | ZIP at author's GitHub Releases; registry = metadata index only | Scales unboundedly; registry stays lightweight |
| Versioning | Latest version only per plugin | YAGNI — history can be added in v1.x if needed |
| Trust level | Only in `registry.json`, set by registry maintainer | Plugin authors cannot self-assign trust |
| Schema structure | Flat array under `plugins[]` | One HTTP fetch, easy to browse, easy to validate |

## `registry.json` Top-Level Structure

```json
{
  "schema_version": "1",
  "updated_at": "2026-03-15T00:00:00Z",
  "plugins": [ ]
}
```

- `schema_version` — incremented only on breaking changes; clients check before parsing
- `updated_at` — ISO 8601; set by CI on publish

## Plugin Entry Schema

```json
{
  "id": "hello-world",
  "name": "Hello World",
  "version": "1.0.0",
  "description": "Greets the user by name",
  "author": "jarvis-community",
  "trust_level": "verified",
  "download_url": "https://github.com/author/plugin/releases/download/v1.0.0/hello-world-1.0.0.zip",
  "checksum_sha256": "abc123...",
  "tags": ["demo", "lua"],
  "min_jarvis_version": "0.8.0",
  "homepage": "https://github.com/author/plugin",
  "published_at": "2026-03-15T00:00:00Z"
}
```

### Field Reference

| Field | Type | Required | Description |
|---|---|---|---|
| `id` | string (kebab-case) | ✅ | Unique plugin ID — must match `plugin.json` id |
| `name` | string | ✅ | Human-readable name for GUI browsing |
| `version` | string (semver) | ✅ | Latest published version |
| `description` | string | ✅ | Short description for GUI card |
| `author` | string | ✅ | GitHub username or org |
| `trust_level` | `"verified"` \| `"community"` \| `"experimental"` | ✅ | Set by registry maintainer only |
| `download_url` | string (URL) | ✅ | Direct link to ZIP archive (GitHub Release asset) |
| `checksum_sha256` | string (hex) | ✅ | SHA-256 of the ZIP; verified before install |
| `tags` | string[] | ✅ | Filter tags (e.g. `demo`, `lua`, `http`, `automation`) |
| `min_jarvis_version` | string (semver) | ✅ | Minimum Jarvis version required |
| `homepage` | string \| null | ✅ | Plugin repository or docs URL |
| `published_at` | string (ISO 8601) | ✅ | Publication date; used for "newest" sort |

### Trust Levels

| Level | Meaning | Who assigns |
|---|---|---|
| `verified` | Reviewed by core team, follows all conventions | Core maintainers |
| `community` | Submitted via PR, passes CI schema validation | Contributor + maintainer merge |
| `experimental` | Early-stage or untested; install at own risk | Author self-submit |

## Invariants

- `id` in registry entry MUST match `id` in the plugin's `plugin.json`
- `checksum_sha256` MUST be computed after ZIP is built — never guessed
- `trust_level` MUST NOT appear in `plugin.json` (ADR-014 stability)
- GUI hides plugins where `min_jarvis_version > current_app_version`
- Registry URL: `https://raw.githubusercontent.com/vovazlo97/jarvis-marketplace/main/registry.json`

## What This Does NOT Cover

- Multiple versions per plugin (deferred to v1.x)
- Plugin removal / deprecation (deferred to v1.x)
- Signed registry (deferred to v1.x)
- Search API (static JSON only — client-side filter)
