# Plugin Trust Model

## Trust Levels

| Level | Badge Color | Meaning |
|---|---|---|
| `verified` | Green | Reviewed by Jarvis core team; follows all conventions; passes all CI checks |
| `community` | Blue | Submitted by contributor; passes CI schema validation; code reviewed by maintainer |
| `experimental` | Orange | Early-stage or untested; install at your own risk |

## Who Sets Trust Level

**Only registry maintainers** set `trust_level` in `registry.json`.
It MUST NOT appear in `plugin.json` — doing so has no effect (ADR-014).

## Upgrade Path

| From | To | Requirement |
|---|---|---|
| `experimental` | `community` | Maintainer reviews plugin source; CI passes |
| `community` | `verified` | Core team audit; 30-day track record; no security issues |

## Revocation

Maintainers may downgrade or remove a plugin from the registry if:
- Security vulnerability discovered
- Plugin becomes unmaintained and broken
- Author requests removal
