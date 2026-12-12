# Multi-tenancy

**Status:** Strict tenant isolation is Approved (P001 §12). The mechanism is Proposed (D-103). SQL is illustrative and untested.

## Definition

A tenant is one organizer workspace. A person has one account and may belong to several tenants, with a role in each.

## Recommended approach

A shared database and schema, with `tenant_id` on every tenant-owned row and PostgreSQL row-level security as the second line of defence.

| Option | Isolation | Cost and operation | Verdict |
|---|---|---|---|
| Shared tables with row-level security | Strong if tested | One schema, simple to run | Recommended |
| Schema per tenant | Stronger separation | Migrations slow down as tenants grow | Rejected |
| Database per tenant | Strongest | Expensive at small scale | Possible later for an enterprise customer |

## Two independent layers

**1. Backend.** The tenant comes from the signed-in user's membership, never from an unchecked request field. Services receive a tenant context; repository functions require it.

**2. Database.**

```sql
ALTER TABLE events ENABLE ROW LEVEL SECURITY;
ALTER TABLE events FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON events
  USING      (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid)
  WITH CHECK (tenant_id = NULLIF(current_setting('app.tenant_id', true), '')::uuid);
```

Each transaction starts with `SELECT set_config('app.tenant_id', $1, true)`. The setting ends with the transaction, so it cannot leak through a connection pool. A missing setting matches no rows.

## Database roles

PostgreSQL superusers and roles with `BYPASSRLS` ignore these policies. Managed databases commonly hand out a powerful default login, so **the application must not connect with the default role**.

| Role | Purpose | Rights |
|---|---|---|
| `tickevents_migrator` | Migrations | Owns tables; not used at runtime |
| `tickevents_app` | Organizer requests | Row access through tenant policies; no bypass |
| `tickevents_public` | Marketplace | Reads views of published, public event fields only |
| `tickevents_platform` | Console and system jobs | Narrow, explicit policies; every use audited |

The migrator and application roles exist since Phase 01; the other two arrive with their features. The application checks at startup that its role is not a superuser, cannot bypass row-level security, cannot create roles or databases, and neither owns nor can change the schema. Otherwise it refuses to start.

## Paths that cross tenants

Most leaks happen here, so each has a designed route:

| Path | Handling |
|---|---|
| Marketplace | Public view exposing approved columns only |
| Attendee portal | Policies keyed to the verified attendee identity, not a tenant |
| Payment callbacks | Look up the payment by provider reference through one narrow function, then set its tenant |
| Background jobs | Each job stores its tenant and sets it before running |
| Scanner | Device and agent are bound to a tenant and event |
| Console | Platform role, reason required for personal data, audited |
| Agency users | Switch between memberships; one active tenant per request |
| Reports across tenants | Aggregates without attendee data |

## Beyond the database

- Object storage keys start with the tenant ID, and access uses short-lived signed links.
- Cache keys, search indexes and job payloads include the tenant.
- Logs carry the tenant ID, never attendee details.
- Requests for another tenant's record return 404, not 403, so its existence is not revealed.

## Levels below and above the tenant

| Level | Design |
|---|---|
| Platform owner | SyncScore staff are not members of tenants. They use the platform role, with a reason and an audit record |
| Agency | An agency is a tenant. Each client has its own workspace, also a tenant, and agency staff hold memberships in it. A client's data is never mixed with the agency's |
| Event | A membership can be limited to named events. This is checked after the tenant, and narrows access only |
| Settings, branding and money | Ordinary tenant-owned rows under the same policies. Branding never changes the platform's own identity |

The active tenant is never taken from a header alone. The address names a workspace, and the backend confirms the signed-in person's membership on every request.

## What exists today

| Prepared | Not implemented |
|---|---|
| Separate migration and application logins; the application refuses a privileged login; tests prove it cannot change the schema | Tenants, memberships, sign-in, `tenant_id`, policies, cross-tenant tests, platform and public roles |

No tenant isolation is claimed until TEN-1 to TEN-7 pass in P03.

## Acceptance criteria

- **TEN-1** An automated test lists all tables and fails if a tenant table lacks row-level security, forced security, a policy or `tenant_id`.
- **TEN-2** Every tenant endpoint has a test in which tenant B tries to read, change and delete tenant A's data.
- **TEN-3** With no tenant set, the application role reads zero rows.
- **TEN-4** Writing a row for another tenant fails at the database.
- **TEN-5** A foreign key cannot connect rows of two tenants.
- **TEN-6** Alternating tenants on a one-connection pool shows no carry-over.
- **TEN-7** The application refuses to start with a privileged role.
