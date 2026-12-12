# Railway deployment design

**Status:** Railway is Approved as the host (P001 §4). This design is Proposed. **No Railway project or service has been created.** Creating one needs approval.

Platform facts below come from Railway's documentation, read on 2026-12-12. Recheck them before acting.

## Proposed services

| Service | Source | Public | Notes |
|---|---|---|---|
| `api` | Backend image, `api` command | Yes | Health check on `/health/ready` |
| `worker` | Same image, `worker` command | No | From P03 |
| `web` | Static build | Yes | Could be served by `api`; decide with D-120 |
| `postgres` | Railway PostgreSQL | No | Private network only |
| Storage | Bucket | Through signed links | From P05 |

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
- [PostgreSQL](https://docs.railway.com/databases/postgresql)
- [Point-in-time recovery](https://docs.railway.com/volumes/point-in-time-recovery)
