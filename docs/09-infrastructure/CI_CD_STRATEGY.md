# CI/CD strategy

**Status:** Automated build, test and deployment are Approved (P001 §4). The pipeline is [ci.yml](../../.github/workflows/ci.yml); it runs on every pull request and again on `main`. The steps after staging exists are Proposed.

## What happens today

1. A pull request needs five passing checks: `backend`, `frontend`, `browser`, `container` and `supply-chain`.
2. A merge runs them again on `main`, in about 13 minutes. Meanwhile Railway shows **"Waiting for CI"**. That is the normal hold, not a fault.
3. If all pass, Railway builds and deploys the web service. If one fails, Railway skips that version and the one before stays live.
4. **After each merge, check that the run on `main` passed.** On 2026-12-19 it failed for pull request #32 (BUG-002), Railway skipped that version, and the next pull request was merged before anyone noticed.

This differs from "Production" below: the environment Railway calls `production` follows `main`. That is acceptable only while it has no address, API or data. Change it when the real production is set up.

## On every pull request (P01)

| Job | Checks |
|---|---|
| Backend | Format, clippy, build, unit and integration tests with PostgreSQL |
| Frontend | Format, lint, types, unit tests, build |
| Contract | Generated OpenAPI and TypeScript types are current |
| Browser | Critical journeys, accessibility, page overflow at matrix widths. One job for each of Chromium, Firefox and WebKit; `browser` passes when all three do |
| Migrations | Apply to an empty database |
| Supply chain | Secrets, vulnerabilities, licences |
| Documentation | Relative links resolve |

A further job builds the backend container, runs it without root rights and checks that it stops cleanly. It then builds the web image and checks its routing, caching and security headers against the running API. All of this runs with production settings and starts from an empty database; an account saved through the web image must survive a restart of the database and the API. Jobs run in parallel. All run on every change for now; skip unrelated ones only if time or cost requires it. Aim for under ten minutes.

## After merge to `main`

Build one image, tagged with the commit. Once staging exists, deploy it there, run migrations, then a short smoke test. Nightly: full browser set, concurrency tests, dependency scan.

## Production

A release tag and a named approval start the deployment of the image already tested in staging. See [RELEASE_MANAGEMENT](RELEASE_MANAGEMENT.md). Production is never deployed automatically from `main`.

## Pipeline security

- Read-only permissions by default, raised per job.
- Third-party actions pinned to full commit hashes.
- Pull requests never receive production secrets.
- Deployment credentials limited to one environment.
- Build output lists its dependencies (software bill of materials) from P13.

## Failure rules

A red `main` is fixed or reverted before new work. Checks are not skipped to meet a date. Unreliable tests are treated as defects.

## Cost

Private repositories use GitHub Actions minutes from the account's allowance. Check the plan's limit in P01 (D-206).
