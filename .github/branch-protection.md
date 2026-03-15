# Branch Protection Rules — `main`

Rules are **applied via GitHub API** (not manual Settings UI). See the `gh api` command below to reapply if reset.

## Active Rules (as of 2026-03-15)

| Setting | Value |
|---|---|
| Require pull request before merging | ✅ enabled |
| Required approving reviews | 0 (single-maintainer repo) |
| Dismiss stale pull request approvals when new commits are pushed | ✅ enabled |
| Require status checks to pass before merging | ✅ enabled |
| Required status checks | `Test (Linux)`, `Test (Windows)`, `Smoke (Windows)` |
| Require branches to be up to date before merging | ✅ enabled (`strict: true`) |
| Enforce admins | ❌ disabled (owner can bypass in emergency) |
| Allow force pushes | ❌ disabled |
| Allow deletions | ❌ disabled |
| Restrict who can push | ❌ unrestricted (`restrictions: null`) |

## Reapply via GitHub CLI

```bash
gh api repos/vovazlo97/jarvis/branches/main/protection \
  --method PUT \
  --field required_status_checks='{"strict":true,"contexts":["Test (Linux)","Test (Windows)","Smoke (Windows)"]}' \
  --field enforce_admins=false \
  --field required_pull_request_reviews='{"required_approving_review_count":0,"dismiss_stale_reviews":true}' \
  --field restrictions=null
```

## Why These Status Checks

| Check | Job name in ci.yml | Reason |
|---|---|---|
| `Test (Linux)` | `test-linux` | Core logic tests — fast, no DLLs needed |
| `Test (Windows)` | `test-windows` | Full unit + integration tests with native DLLs |
| `Smoke (Windows)` | `smoke-windows` | Release binary size check (>1 MB) |

`fmt` and `clippy` are informational — violations are visible in CI but do not block merge
(clippy runs only on Linux `--no-default-features`; full workspace clippy is on Windows).

## Notes

- `enforce_admins: false` — repo owner (vovazlo97) can merge without passing checks in an emergency.
  Re-enable with `--field enforce_admins=true` for stricter governance.
- `required_approving_review_count: 0` — single-maintainer project; no peer review required.
  Bump to `1` when external contributors are active.
- Status check names must exactly match the `name:` field of the CI job (case-sensitive).
