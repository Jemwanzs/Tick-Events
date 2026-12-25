# Railway deployment design

**Status:** Railway is Approved as the host (P001 §4). This design is Proposed. **The owner created a Railway project on 2026-12-13 and linked it to the repository** (D-024); its current set-up is below. Changing it, or adding services, needs approval.

Platform facts below come from Railway's documentation, read on 2026-12-12 and 2026-12-13, and the prices and deployment rules again on 2026-12-20. Recheck them before acting.

## Current Railway project

As of 2026-12-25, after D-039: the whole application in `production` for testing. `staging` is unchanged since 2026-12-20 (D-177) and no longer used.

| Item | `production` | `staging` |
|---|---|---|
| Services | `@tickevents/web`, `api`, `migrate`, `Postgres` (17). **No worker** until a domain and Resend exist | `@tickevents/web`, `api`, `migrate`, `Postgres` (17) |
| Region | Amsterdam, also the database's volume | Amsterdam, also the database's volume |
| Public address, TCP proxy | A Railway-generated address on `web`, given to the owner and kept out of this repository; no TCP proxy | None |
| Source | `main` | `main` |
| Waits for CI | Yes, all three services built from the repository | Yes, all three services built from the repository |
| Rebuilds when these change | `apps/web/**`, `package.json`, `package-lock.json` for web; `backend/**` for `api` and `migrate` | The same |
| Build | `apps/web/Dockerfile`; `backend/Dockerfile` | The same |
| Health check | `/`; `/health/ready` for `api` | The same |
| Variables | Those under [Settings](#production-settings), with new secrets made for production; `WEB_ACCOUNTS=true` on web (D-039) | Those under [Settings](#production-settings), set on the service that needs them |
| Backups | Daily, weekly and monthly, switched on 2026-12-25; a restore has not been tried | Daily, weekly and monthly, switched on. The first had not run yet on 2026-12-20 |

Pro plan: 20 dollars a month, which includes 20 dollars of use.

The set-up was corrected on 2026-12-14 with the owner's approval (D-126): before that it ran the development server and deployed without waiting for CI. Saving a setting in the dashboard has moved the region to us-west2 before. Check the region after any dashboard change.

## Production for testing (D-039)

Made on 2026-12-25 at the owner's request, without staging first. The database was created in Amsterdam (Railway first put it in us-west2, and it was moved while empty), the two logins were made with [bootstrap.sql](../../backend/database/bootstrap.sql) from inside the database container, and new passwords and keys were made for production and stored only in Railway. `ENCRYPTION_KEYS` is readable by the owner in Railway's variables: keep a copy in a password manager.

| Check, through the public address | Result |
|---|---|
| Web server, API and database together: `/api/v1/status` | `available` |
| Migrations before traffic | `migrate` ran and ended; `api` became ready after it |
| An app address that is not the home page | Loads |
| `/api/v1/system/status` | 404, as production should |
| Security headers | HSTS, CSP, `nosniff`, `DENY` framing, referrer policy |
| A change sent from another site | Refused with 403 |
| Search engines | `noindex` on every page |

**Not done yet:** a worker and email (no domain, no Resend key), so nobody can confirm an address by email; the account pages, which need the Dockerfile change of D-039 merged; a restore test; monitoring (GAP-042); the forged visitor address check (GAP-036).

**Found on the way:** CI on `main` failed after #46 in one Firefox test (GAP-060), so #46 had not been deployed anywhere until the job was rerun. Railway skips a deployment whose commit failed its checks and does not try again after a rerun; the first production deployments were started by hand.

**Operator actions while there is no email.** An address can only be confirmed by its link, and no link can be sent. For the owner's own account, on 2026-12-25, an operator set `email_verified_at` for that one address with `psql` as `postgres`, through `railway ssh` into the `Postgres` service, printing only counts. Do this only for an address whose owner asked in person, and stop once the worker sends email.

**Appointing the first platform owner.** The image has no shell, so `tickevents appoint-platform-owner <address>` runs as a one-time start command of `migrate`, which holds the migration login (D-119). Afterwards the start command goes back to `/usr/local/bin/tickevents migrate`, so that the address does not stay in the service settings. The account must be confirmed and have two-step sign-in. Done on 2026-12-26 for the owner's account, after migration 0013 was applied: the command answered that the account is the platform owner and was signed out everywhere, and the start command was put back.

## Audit of 2026-12-20

The state that morning, before anything was added. Asked for in P006A. "Verified" names what was run.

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

For `production`. Where `staging` already has it, that is said.

| Subject | State |
|---|---|
| Frontend to API | Configured but unverified: `API_UPSTREAM` is set, the API is missing. Verified in staging |
| API and worker variables | Missing, because the services do not exist. Set for the API in staging. Names and rules are in [ENVIRONMENT_STRATEGY](ENVIRONMENT_STRATEGY.md#configuration) |
| PostgreSQL, its two logins, private network | Missing. Verified in staging |
| `LIMITS_KEY`, `ENCRYPTION_KEYS` | Missing. Made when the API is created, never earlier |
| Sessions and cookies | Verified in tests: `__Host-` cookies, HTTPS only, outside development |
| CORS and allowed origins | Not applicable: one address for browser and API. Changes from other sites are refused (verified) |
| Public address | Missing (DEP-009) |
| Web health check | Verified |
| API health checks | Verified in CI and in staging |
| Migrations | Verified in CI and in staging, as a service of their own |
| Security headers | Verified in CI on the web image |
| Logs | Web: verified on Railway. API and worker: JSON without personal data, verified in tests |
| Monitoring | Missing (GAP-042) |
| Backups | Missing: there is no database. Scheduled in staging; a restore has not been tried |
| Email (Resend) | Missing: needs a domain and a key (DEP-003, DEP-009) |
| SMS | Not yet applicable (P05, P06; GAP-044) |

## First hosted copy

Approved by the owner and made on 2026-12-20 (D-177): the `staging` environment above, with generated data only and no public address. The logins for migrations and for the application were made with [bootstrap.sql](../../backend/database/bootstrap.sql). Only `migrate` holds the migration login (D-119).

**Checked on Railway the same day,** from inside the containers:

| Check | Result |
|---|---|
| Order of a release | `api` answered 503 until `migrate` had applied all 11 migrations and ended by itself; then its health check passed |
| Web server to API to database | `/api/v1/status` answers `available` through the web server |
| Saving | An account registered through the web server is in the database. The same request from another site is refused with 403 |
| Persistence | The account is still there after restarts of the database and the API. The API reconnected by itself |
| Isolation | 23 of 26 tables force it; the other three hold no tenant or personal data. The application's login sees no account without a signed-in person |
| Connections to the database | Encrypted, and made with the restricted login |
| Logs | No address, password or connection string in those of the API |

**Not checked yet:** the forged visitor address (GAP-036, needs a public address), restoring a backup, speed from Kenya, and signing in, which needs a confirmed address and so needs email.

**Next, each with its own approval:**

1. `worker`, when a domain and a Resend key exist. Outside development it refuses to start without them. Until then nobody can confirm an address, so account pages stay off everywhere.
2. A public address for staging, after access control and a banner (GAP-051).
3. The same services in `production`, before any real account: terms and a privacy notice (GAP-040), legal advice on the region (D-203), a tested restore and the independent review (GAP-033).

**Traps met:** Railway's PostgreSQL template installs version 18, so the image is set to `postgres-ssl:17`. In Git Bash set `MSYS_NO_PATHCONV=1`, or values that start with `/` turn into Windows paths. New services start in us-west2 unless told otherwise.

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

1. Done 2026-12-20: the `migrate` service ends without being started again, and its image needs no command shell.
2. `X-Real-IP` cannot be forged by a visitor (GAP-036). This needs a public address, so it comes last.
3. The API listens on IPv4. Private names resolve to IPv4 and IPv6 in environments created after 16 October 2025, and to IPv6 only in older ones. Use a new environment.
4. Done 2026-12-20: the memory each service really uses; see [Cost](#cost).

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

| Staging, without visitors | Memory measured 2026-12-20 | Dollars a month |
|---|---|---|
| `web` | 60 MB | 0.6 |
| `api` | 45 MB | 0.5 |
| `Postgres` | 65 to 120 MB, and its volume | 1 to 2 |
| `migrate` | Runs for seconds | 0 |
| **Together** | | **About 2 to 3**, under the 3 to 6 approved |

The Pro plan's 20 dollars already include 20 dollars of use. Railway projects 12.39 dollars for all of the owner's projects together this period, so staging should fit without a higher bill. These figures leave out point-in-time recovery. The account has no usage limit; the owner should set one.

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
