# CI/CD strategy

**Status:** Automated build, test and deployment are Approved (P001 §4). The pull request pipeline is written in [ci.yml](../../.github/workflows/ci.yml) and passes a syntax check. All five jobs passed on pull request 1 on 2026-12-13, in about four minutes. The web image steps were added later and have not run yet (GAP-021). Deployment steps are Proposed.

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

A further job builds the backend container, runs it without root rights and checks that it stops cleanly. It then builds the web image and checks its routing, caching and security headers against the running API. Jobs run in parallel. All run on every change for now; skip unrelated ones only if time or cost requires it. Aim for under ten minutes.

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
