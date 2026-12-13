# Git workflow

**Status:** Proposed (D-117). No GitHub settings have been changed.

## Branches

`main` is the only permanent branch and always releasable. Work happens on short-lived branches that merge back through pull requests.

| Type | Pattern | Example |
|---|---|---|
| Feature | `feat/<phase>-<topic>` | `feat/p01-health-checks` |
| Fix | `fix/<topic>` | `fix/hold-expiry` |
| Documentation | `docs/<topic>` | `docs/pricing-decision` |
| Maintenance | `chore/<topic>` | `chore/update-axum` |

There is no `develop` branch. Staging follows `main`; production follows approved release tags. See [RELEASE_MANAGEMENT](../09-infrastructure/RELEASE_MANAGEMENT.md).

**Exception:** the first commit goes directly on `main`, because an empty repository has nothing to branch from.

## Commits

Conventional Commits: `type(scope): summary`, in the imperative. The body explains why and names requirement or decision IDs.

```text
feat(access): make admission idempotent per scan

A lost response made the scanner show "already used" on retry.
Store the scan ID and return the original result. Refs SEC-014.
```

## Pull requests

Small, with one concern. The description covers purpose, requirement IDs, testing done, screenshots at narrow and wide widths for interface changes, risks and what was not tested. Squash merge, so each entry on `main` is one change.

With one developer, an independent approval may not be possible. CI must still pass, and the author completes the review checklist. Changes to money, admission, tenancy or authentication should get a second reviewer.

## Recommended GitHub settings

For `main`: require a pull request, passing checks, resolved conversations and linear history; block force-push and deletion. Also enable secret scanning, push protection and dependency alerts where available.

**Plan limit:** none while the repository is public (D-019): rulesets are free there. On the free plan a private repository cannot enforce them.

To add the rules: **Settings → Rules → Rulesets → New branch ruleset**, target the default branch, then turn on "Require a pull request before merging", "Require status checks to pass" with `backend`, `frontend`, `browser`, `supply-chain` and `container`, and "Block force pushes". In force since 2026-12-13.

## Never without authorization

Force-push, rewrite shared history, delete shared branches, discard someone else's changes, or bypass checks.

## Undoing

Use `git revert` for anything already shared. If a secret was committed, follow [SECURITY.md](../../SECURITY.md): rotate first.
