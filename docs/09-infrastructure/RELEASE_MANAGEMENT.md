# Release management

**Status:** Proposed. No release has been made.

## Versions

Semantic versioning with tags such as `v0.1.0`. Versions stay below 1.0 until commercial launch. Frontend and backend share one version. The scanner also reports its version, because installed copies can be older.

## Release steps

1. All checks pass on `main`, and staging runs the same image.
2. Update [CHANGELOG](../../CHANGELOG.md).
3. Review migrations: compatible with the running version? Any long lock?
4. Check the event calendar. No release during a live event or the two hours before it, except for an S1 fix.
5. The product owner approves.
6. Tag, deploy, migrate, smoke test.
7. Watch errors, latency and payments for 30 minutes.
8. Update [PROJECT_STATUS](../10-project-governance/PROJECT_STATUS.md).

## Rollback

| Problem | Response |
|---|---|
| Fault in code | Redeploy the previous image. Possible because migrations are backward compatible |
| Fault in a migration | New corrective migration. Restore only for data loss |
| Fault in a feature | Turn off its switch, if it has one |
| Scanner fault | Publish a corrected version; agents reload between sessions |

Decide within 15 minutes when money, admission or privacy is affected. Roll back first, then investigate.

## Feature switches

Used to release unfinished or risky work safely, set by environment, market or tenant. Each has an owner and a removal date. They never replace permission checks.

## Emergency fixes

Branch from the released tag, make the smallest change, run all checks, get approval, release, then merge to `main`. Write the review afterwards.
