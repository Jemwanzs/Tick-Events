# Railway deployment design

**Status:** Railway is Approved as the host (P001 §4). This design is Proposed. **The owner created a Railway project on 2026-12-13 and linked it to the repository** (D-024); its current set-up is below. Changing it, or adding services, needs approval.

Platform facts below come from Railway's documentation, read on 2026-12-12 and 2026-12-13, and the prices and deployment rules again on 2026-12-20. Recheck them before acting.

## Current Railway project

Inspected read-only on 2026-12-20 through Railway's tools. **Only the web app is hosted. There is no API, worker or database on Railway, in any environment.**

| Item | Now |
|---|---|
| Environments | `production` only |
| Services | One: `@tickevents/web`. No volume, bucket, database or pending change |
| Source | Branch `main`; rebuilds when `apps/web/**`, `package.json` or `package-lock.json` change |
| Build and start | `apps/web/Dockerfile`: the built app, served by Caddy |
| Waits for CI | Yes |
| Live version | Commit `319738d` (pull request #33), deployed 2026-12-20 after all CI checks passed; health check on `/` passed |
| Region | **us-west2 (California).** Amsterdam until 2026-12-19; changed back with the deployment of 2026-12-20 (GAP-049) |
| Address | None, public or custom, and no TCP proxy |
| Variables | `API_UPSTREAM` only. It names an API that does not exist yet |
| Cost | Pro plan: 20 dollars a month, which includes 20 dollars of use. This project used about 0.12 dollars in the first 13 days of the period |

The set-up was corrected on 2026-12-14 with the owner's approval (D-126): before that it ran the development server and deployed without waiting for CI. Saving a setting in the dashboard has moved the region to us-west2 before. Check the region after any dashboard change.

## Audit of 2026-12-20

Asked for in P006A. "Verified" names what was run.

| Component | Code | Checked | On Railway |
|---|---|---|---|
| Web app (React, Vite, TypeScript), `apps/web` | Public page and layouts. Account pages are built and left out of a normal build (P03-A6) | Verified in CI and locally: 162 tests, production build, three browsers | Deployed; healthy; no address, so nobody can open it |
| API (Rust, Axum), `backend`, command `api` | Accounts, sessions, two-step sign-in, workspaces, roles, members, staff boundary | Verified in CI and locally | **Developed, not deployed** |
| Worker, same image, command `worker` | Background jobs and email | Verified against a local folder. Never sent a real email | **Developed, not deployed** |
| PostgreSQL 17, `backend/migrations` | 11 migrations, 26 tables, 38 foreign keys, 74 checks | Verified in CI and locally, including isolation between workspaces | **Not provisioned** |

**Why the backend is not there:** nothing failed. It has an image that CI builds and runs, but adding services costs money and needs the owner's approval, which has not been asked for with figures until now (D-153, D-177). The web service does not depend on it: a normal build makes no API requests.

**What was looked for and not found:** saved data in the browser (only the theme and whether the menu is collapsed), an in-memory or SQLite database, demonstration data or a fixed local address in a normal build.

**Frontend to database and back** is verified outside Railway in two ways. The browser tests register, confirm, sign in and recover an account with the real API, worker and database. The `container` job runs the same two images Railway would run, with production settings: the API takes no traffic until the migrations are applied, an account saved through the web image is still there after the database and the API restart, and a request from another site is refused.

## Production settings

| Subject | State |
|---|---|
| Frontend to API | Configured but unverified: `API_UPSTREAM` is set, the API is missing |
| API and worker variables | Missing on Railway, because the services do not exist. Names and rules are in [ENVIRONMENT_STRATEGY](ENVIRONMENT_STRATEGY.md#configuration) |
| PostgreSQL, its two logins, private network | Missing |
| `LIMITS_KEY`, `ENCRYPTION_KEYS` | Missing. Made when the API is created, never earlier |
| Sessions and cookies | Verified in tests: `__Host-` cookies, HTTPS only, outside development |
| CORS and allowed origins | Not applicable: one address for browser and API. Changes from other sites are refused (verified) |
| Public address | Missing (DEP-009) |
| Web health check | Verified |
| API health checks | Verified in CI; nothing to check on Railway |
| Migrations | Verified in CI, as a step of their own |
| Security headers | Verified in CI on the web image |
| Logs | Web: verified on Railway. API and worker: JSON without personal data, verified in tests |
| Monitoring | Missing (GAP-042) |
| Backups | Missing: there is no database. Railway switches daily, weekly and monthly backups on for databases in a Pro workspace |
| Email (Resend) | Missing: needs a domain and a key (DEP-003, DEP-009) |
| SMS | Not yet applicable (P05, P06; GAP-044) |

## First hosted copy

Proposed (D-177). **Nothing below happens before the owner approves it.** A new `staging` environment, all in Amsterdam, with generated data only and no public address:

1. `postgres`: Railway's PostgreSQL template, version 17, private network only. Check that its backup schedules are on.
2. Run [bootstrap.sql](../../backend/database/bootstrap.sql) once as its administrator, with two new passwords. It creates the logins for migrations and for the application, and the database.
3. `migrate`: the backend image with the command `/usr/local/bin/tickevents migrate`, and no restart. Only this service has `MIGRATION_DATABASE_URL` (D-119).
4. `api`: the same image; health check `/health/ready`. It may start at the same time as `migrate`: Railway sends it no traffic until the schema is ready.
5. `web`: as in production, with `API_UPSTREAM` pointing to the API of this environment.
6. Check from inside the web container that `/api/v1/status` answers `available`, then the points under "To prove in the first staging deployment".

`worker` follows when a domain and a Resend key exist, because outside development it refuses to start without them. Until then nobody can confirm an address, so account pages stay off everywhere. A public address for staging also waits for access control (GAP-051).

`production` gets the same services only after staging has passed, and before any real account: terms and a privacy notice (GAP-040), legal advice on the region (D-203), tested backups and the independent review (GAP-033).

## Custom domains

Domains are to come. The app is ready for them: Caddy answers on any host name, there is no base URL in the build (the browser and API share one address), CORS stays closed, and HSTS is sent without `includeSubDomains`, so other subdomains are not affected.

When a domain arrives:

1. Add it to the `web` service in Railway. Railway gives a DNS target and issues the certificate itself.
2. Create the DNS records Railway shows. A root domain (no `www`) needs a DNS provider that can point the root at a name (CNAME flattening or ALIAS); otherwise use `www` and redirect the root at the DNS provider.
3. Wait until Railway shows the domain as verified and the certificate as issued, then run the checks under "Checking a deployment" below against the new address.
4. Record the domain in [ENVIRONMENT_STRATEGY](ENVIRONMENT_STRATEGY.md) and the [dependency register](../10-project-governance/DEPENDENCY_REGISTER.md). Only after it has worked for a while, consider `includeSubDomains` and HSTS preload; both are hard to undo.
5. The site sends `noindex` until launch. Remove it only with the owner's approval.

## Proposed services

| Service | Source | Public | Notes |
|---|---|---|---|
| `api` | Backend image, `api` command | No | Reached through `web`. Health check on `/health/ready` |
| `worker` | Same image, `worker` command | No | Needed as soon as `api` sends email. Its variables are in [ENVIRONMENT_STRATEGY](ENVIRONMENT_STRATEGY.md#configuration) |
| `web` | Web image: the built app and Caddy | Yes | Passes `/api` to `api` over the private network (D-118) |
| `migrate` | Same image, `migrate` command, no restart | No | Runs at each release and ends (D-119) |
| `postgres` | Railway PostgreSQL | No | Private network only |
| Storage | Bucket | Through signed links | From P05 |

## Build and start settings

| Setting | `api` | `web` |
|---|---|---|
| Root directory | `backend` | Repository root, because the build needs the lockfile |
| Dockerfile | `backend/Dockerfile` | `apps/web/Dockerfile` |
| Build and start commands | From the Dockerfile | From the Dockerfile |
| Migrations | By the `migrate` service; `api` gets no traffic before they are applied | None |
| Health check | `/health/ready` | `/` |
| Variables | `APP_ENV`, `DATABASE_URL`, `PORT`, `WEB_ORIGIN`, `LIMITS_KEY`, `ENCRYPTION_KEYS`, `CLIENT_ADDRESS` | `API_UPSTREAM`, such as `api.railway.internal:8080`, and `PORT` |
| Rebuild when these change | `backend/**` | `apps/web/**`, `package-lock.json` |

Set `PORT` to 8080 on `api`, so that `web` knows where to find it. Every variable is listed in [ENVIRONMENT_STRATEGY](ENVIRONMENT_STRATEGY.md#configuration).

**How to define it:** Railway has deprecated `railway.json`, and new services cannot use it. Its replacement is one file, `.railway/railway.ts`, compared and applied with Railway's command-line tool. That file is not written yet: it needs the `railway` package and a real project to compare against. Write it from the table above when staging is approved.

**HTTPS:** Railway ends HTTPS at its edge, and private traffic is encrypted by the platform. Both services send the header that tells browsers to use HTTPS only.

**CORS:** stays closed. The browser sees one address, so `ALLOWED_ORIGINS` is empty.

## To prove in the first staging deployment

1. The `migrate` service ends without being started again, and its image needs no command shell.
2. `X-Real-IP` cannot be forged by a visitor (GAP-036). This needs a public address, so it comes last.
3. The API listens on IPv4. Private names resolve to IPv4 and IPv6 in environments created after 16 October 2025, and to IPv6 only in older ones. Use a new environment.
4. The memory each service really uses, to correct the estimate below.

## Region

Railway lists four regions: California, Virginia, Amsterdam and Singapore. **None is in Africa.**

- **Speed:** every scan and checkout from Kenya travels abroad and back. The delay has not been measured.
- **Privacy:** personal data would be stored outside Kenya (C-02).

**Recommendation (D-203):** use the Amsterdam region (`europe-west4-drams3a`) for all services, so the API and database sit together. Measure from Kenyan mobile networks in the first staging deployment. If scanning misses its target, look at request count and caching before reconsidering the host, which would need explicit approval.

Services with volumes, such as the database, have downtime when moved to another region. Choose before real data exists.

## Releases

- **Migrations** run in the `migrate` service. If they fail, the new API never becomes ready and the old version keeps serving. A pre-deploy command would also work, but it sees the variables of its service, so the running API would hold the migration login (D-119).
- **Health checks** hold traffic until the new version answers. Railway does not keep checking after that, so separate uptime monitoring is needed.
- The application must listen on the `PORT` variable. If hosts are restricted, allow `healthcheck.railway.app`.
- Stop gracefully: finish requests and release jobs.

## Checking a deployment

1. `/health/ready` answers 200 before traffic moves.
2. `https://<web address>/api/v1/status` answers `available`. This proves browser edge, web server, API and database together.
3. An app address that is not the home page loads directly.
4. `/api/v1/system/status` answers 404 in production.
5. The log shows the expected start message and no errors.

## Rolling back

1. Redeploy the previous version in Railway. Nothing is rebuilt.
2. The database stays as it is. Migrations only add, and readiness accepts a newer schema, so the previous version still runs.
3. If a migration itself caused harm, write a corrective one. Restore from backup only for lost or damaged data; see [BACKUP_AND_RECOVERY](BACKUP_AND_RECOVERY.md).
4. Repeat the checks above and record the incident.

Rehearse this in staging before any pilot.

## Database

- The default PostgreSQL service is a single node. High availability, backups and point-in-time recovery are additional features to enable. Production needs at least point-in-time recovery.
- Do not connect the application with the default login. Create the roles in [MULTI_TENANCY](../04-architecture/MULTI_TENANCY.md#database-roles).

## Cost

Railway's prices, read 2026-12-20: memory 10 dollars per GB a month, processor 20 dollars per vCPU a month, volumes and their backups 0.15 dollars per GB a month, traffic out 0.05 dollars per GB. Building is free.

| Part, for one environment with little traffic | Dollars a month | Basis |
|---|---|---|
| `web` | 0.3 | Measured on Railway |
| `api` | 0.5 to 1 | Estimate: 50 to 100 MB |
| `worker`, later | 0.5 to 1 | Estimate: 50 to 100 MB |
| `postgres` with its volume and backups | 1.5 to 4 | Estimate: 100 to 300 MB, 1 to 5 GB stored |
| **Together** | **About 3 to 6** | |

The Pro plan's 20 dollars already include 20 dollars of use. Railway projects 12.39 dollars for all of the owner's projects together this period, so one staging environment should fit without a higher bill. The estimate leaves out point-in-time recovery. The account has no usage limit; set one before adding services.

## Approval checklist before provisioning

Account and billing owner; plan; monthly limit; region (D-203); who has access, with multi-factor; secrets owner; confirmation that only generated data will be used.

## Sources

- [Regions](https://docs.railway.com/deployments/regions)
- [Prices](https://docs.railway.com/pricing/plans)
- [Waiting for CI](https://docs.railway.com/deployments/github-autodeploys)
- [Backups](https://docs.railway.com/volumes/backups)
- [Pre-deploy command](https://docs.railway.com/deployments/pre-deploy-command)
- [Health checks](https://docs.railway.com/deployments/healthchecks)
- [Infrastructure as Code](https://docs.railway.com/infrastructure-as-code)
- [Private networking](https://docs.railway.com/networking/private-networking/how-it-works)
- [PostgreSQL](https://docs.railway.com/databases/postgresql)
- [Point-in-time recovery](https://docs.railway.com/volumes/point-in-time-recovery)
