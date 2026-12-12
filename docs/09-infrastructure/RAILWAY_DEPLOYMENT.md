# Railway deployment design

**Status:** Railway is Approved as the host (P001 §4). This design is Proposed. **No Railway project or service has been created.** Creating one needs approval.

Platform facts below come from Railway's documentation, read on 2026-12-12 and 2026-12-13. Recheck them before acting.

## Proposed services

| Service | Source | Public | Notes |
|---|---|---|---|
| `api` | Backend image, `api` command | No | Reached through `web`. Health check on `/health/ready` |
| `worker` | Same image, `worker` command | No | From P03 |
| `web` | Web image: the built app and Caddy | Yes | Passes `/api` to `api` over the private network (D-118) |
| `postgres` | Railway PostgreSQL | No | Private network only |
| Storage | Bucket | Through signed links | From P05 |

## Build and start settings

| Setting | `api` | `web` |
|---|---|---|
| Root directory | `backend` | Repository root, because the build needs the lockfile and brand files |
| Dockerfile | `backend/Dockerfile` | `apps/web/Dockerfile` |
| Build and start commands | From the Dockerfile | From the Dockerfile |
| Migrations | `/usr/local/bin/tickevents migrate` before the new version starts | None |
| Health check | `/health/ready` | `/` |
| Variables | `APP_ENV`, `DATABASE_URL`, `MIGRATION_DATABASE_URL`, `PORT` | `API_UPSTREAM`, such as `api.railway.internal:8080`, and `PORT` |
| Rebuild when these change | `backend/**` | `apps/web/**`, `assets/brand/**`, `package-lock.json` |

Set `PORT` to 8080 on `api`, so that `web` knows where to find it. Every variable is listed in [ENVIRONMENT_STRATEGY](ENVIRONMENT_STRATEGY.md#configuration).

**How to define it:** Railway has deprecated `railway.json`, and new services cannot use it. Its replacement is one file, `.railway/railway.ts`, compared and applied with Railway's command-line tool. That file is not written yet: it needs the `railway` package and a real project to compare against. Write it from the table above when staging is approved.

**HTTPS:** Railway ends HTTPS at its edge, and private traffic is encrypted by the platform. Both services send the header that tells browsers to use HTTPS only.

**CORS:** stays closed. The browser sees one address, so `ALLOWED_ORIGINS` is empty.

## To prove in the first staging deployment

1. The backend image has no command shell. Railway's documentation does not say whether a pre-deploy command needs one. If it does, run migrations from a separate service.
2. A pre-deploy command sees its service's variables, so the running API would also hold the migration login. A separate migration service avoids this (D-119).
3. The API listens on IPv4. Private names resolve to IPv4 and IPv6 in environments created after 16 October 2025, and to IPv6 only in older ones. Use a new environment.
4. The web image and its server configuration have never run (GAP-021).

## Region

Railway lists four regions: California, Virginia, Amsterdam and Singapore. **None is in Africa.**

- **Speed:** every scan and checkout from Kenya travels abroad and back. The delay has not been measured.
- **Privacy:** personal data would be stored outside Kenya (C-02).

**Recommendation (D-203):** use the Amsterdam region (`europe-west4-drams3a`) for all services, so the API and database sit together. Measure from Kenyan mobile networks in the first staging deployment. If scanning misses its target, look at request count and caching before reconsidering the host, which would need explicit approval.

Services with volumes, such as the database, have downtime when moved to another region. Choose before real data exists.

## Releases

- **Migrations** run as a pre-deploy command, between build and deploy. If it fails, the deployment stops. Set a pre-deploy timeout, because the default has none.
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

No estimate has been made. Before staging is approved, prepare a monthly figure for staging and production: compute, database, recovery storage, traffic and plan fee. Set a spending limit.

## Approval checklist before provisioning

Account and billing owner; plan; monthly limit; region (D-203); who has access, with multi-factor; secrets owner; confirmation that only generated data will be used.

## Sources

- [Regions](https://docs.railway.com/deployments/regions)
- [Pre-deploy command](https://docs.railway.com/deployments/pre-deploy-command)
- [Health checks](https://docs.railway.com/deployments/healthchecks)
- [Infrastructure as Code](https://docs.railway.com/infrastructure-as-code)
- [Private networking](https://docs.railway.com/networking/private-networking/how-it-works)
- [PostgreSQL](https://docs.railway.com/databases/postgresql)
- [Point-in-time recovery](https://docs.railway.com/volumes/point-in-time-recovery)
