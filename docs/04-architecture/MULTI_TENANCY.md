# Multi-tenancy

**Status:** Strict tenant isolation is Approved (P001 §12). The mechanism is Approved (D-103, [ADR 0005](../adr/0005-tenant-isolation.md)) and Implemented in the database since [0002_tenancy.sql](../../backend/migrations/0002_tenancy.sql) and for the first endpoints since P03-M5.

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

**1. Backend.** The tenant comes from the signed-in user's membership, never from an unchecked request field. Services receive a `TenantTx` from the `tenancy` crate; repository functions require it. It opens only for an active member, not a suspended one, and not when the workspace is suspended or closed. Features do not open it themselves: `Workspaces::open` does, and checks the permission in the same step.

**2. Database.**

```sql
ALTER TABLE events ENABLE ROW LEVEL SECURITY;
ALTER TABLE events FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON events
  TO tickevents_app
  USING      (tenant_id = current_tenant_id())
  WITH CHECK (tenant_id = current_tenant_id());
```

`current_tenant_id()` reads `app.tenant_id`, which each transaction sets with `set_config(…, true)`; `current_user_id()` does the same for the signed-in person. Each setting ends with the transaction, so it cannot leak through a connection pool. A missing setting matches no rows. A person may list their own workspaces only while none is open.

**Adding a tenant table:** copy the pattern of `membership_roles` in that migration: a required `tenant_id`, forced security, one policy, `(tenant_id, …)` foreign keys, and only the rights the code uses. Then run the tests; TEN-1 names whatever is missing.

## Database roles

PostgreSQL superusers and roles with `BYPASSRLS` ignore these policies. Managed databases commonly hand out a powerful default login, so **the application must not connect with the default role**.

| Role | Purpose | Rights |
|---|---|---|
| `tickevents_migrator` | Migrations, and appointing the first platform owner | Owns tables; not used at runtime. Row-level security binds it too: policies name each thing the command does |
| `tickevents_app` | Organizer requests | Row access through tenant policies; no bypass |
| `tickevents_public` | Marketplace | Reads views of published, public event fields only |
| `tickevents_platform` | Console and system jobs | Narrow, explicit policies; every use audited |

The migrator and application roles exist since Phase 01; the other two arrive with their features. Staff use the application's login inside a staff transaction (`StaffTx`, P03-M10). They read their own roles, the platform's history and the names of fellow staff. Since P04-M2 they may also change platform settings, ask for and decide on approvals, add platform history, invite staff, and change other staff members' roles, suspensions and sessions (never their own), each only as themselves and only through policies that require a staff transaction. Whoever holds the link of a staff invitation sees that one invitation and accepts it as themselves (`linked_staff_invitation()`, an ordinary function with the caller's rights). These platform tables carry no `tenant_id` and are listed, with each policy word for word, in the isolation guard. The guard allows exactly one SECURITY DEFINER function on platform tables, `staff_role_holders()`, which answers only inside a staff transaction (D-190, approved D-037). The console reaches workspace data through `console_*` functions, each named in the guard and answering only in a staff transaction (ADR 0010). One function answers a workspace as well: `workspace_entitlements(tenant, at)` returns the published terms of the subscription in force, only when the tenant asked about is the transaction's own or the caller is staff, and the guard matches that condition word for word (D-306). Feature flags add no exception (D-322): `feature_flags` and `feature_flag_rules` are platform tables that every transaction may read, like `platform_settings`, because the flag service answers inside a workspace's own transaction; only staff change them. A workspace's own rules are in `workspace_feature_rules`, which carries `tenant_id` and is isolated like any tenant table. Discounts add none either (D-324): the register `commercial_adjustments` is a platform table that only staff read, and a discount for one workspace is also linked in `workspace_commercial_adjustments`, which carries `tenant_id`; staff write it only through `console_link_workspace_adjustment` and `console_record_workspace_adjustment`, both named in the guard. Legal documents add none (D-325, D-326): `legal_documents` and `legal_document_versions` are platform tables that only staff change, with no delete; every transaction reads published versions and their documents, never a draft. `legal_acceptances` is a person's own table, read by its owner and by staff, and never changed or deleted. Verification configuration adds none (D-327): `organizer_types` and `verification_requirements` are platform tables that only staff read and change, with no delete; a requirement's only change is retiring it, and a retired one is out of reach of any update. Verification cases are tenant-owned (D-328): `verification_cases`, `verification_case_requirements` and `verification_case_steps` carry `tenant_id`, every foreign key between them includes it, and a workspace reads only its own rows and writes none. Staff reach them only through `console_verification_cases`, `console_verification_case_requirements`, `console_verification_case_steps`, `console_open_verification_case` and `console_step_verification_case`, each named in the guard; the functions read organizer type names through a read policy granted only to their owner. Support cases add none (D-329): a case belongs to the person who opened it, not to a workspace, so `support_cases`, `support_case_messages` and `support_case_events` are person-owned tables whose policies check `current_user_id()`. The workspace a case is about grants nobody else anything, and a suspended or closed workspace does not stop its owner asking for help. Internal notes (`support_case_notes`) have no policy for the application at all. Staff reach every support table only through `console_support_cases`, `console_support_case_messages`, `console_support_case_notes`, `console_support_case_events`, `console_step_support_case`, `console_reply_support_case` and `console_note_support_case`, each named in the guard. The approval engine and the staff register (P04-M2) use it, and so do the policies through which staff read other people's roles and suspensions. A policy on a person's tables that reaches other people is listed word for word as well. The application checks at startup that its role is not a superuser, cannot bypass row-level security, cannot create roles or databases, and neither owns nor can change the schema. Otherwise it refuses to start.

## Paths that cross tenants

Most leaks happen here, so each has a designed route:

| Path | Handling |
|---|---|
| Marketplace | Public view exposing approved columns only |
| Attendee portal | Policies keyed to the verified attendee identity, not a tenant |
| Payment callbacks | Look up the payment by provider reference through one narrow function, then set its tenant |
| Background jobs | The database allows a job only for the tenant and person of the transaction that adds it. The job runs with exactly those (`JobTx`). Only the queue's own transactions see the table, and they see nothing else |
| Scanner | Device and agent are bound to a tenant and event |
| Console | Platform role, reason required for personal data, audited |
| Agency users | Switch between memberships; one active tenant per request |
| Reports across tenants | Aggregates without attendee data |

Signing in comes before any of these. It uses `LookupTx`, which sees only the one account, session or link that matches what was presented, and no workspace.

Accepting an invitation is the one way into a workspace for someone who is not a member yet. `InvitedTx` finds the workspace by the hash of the link and opens it for that one purpose. The `workspaces` crate checks the invitation, its sender and the person's confirmed address before `join` makes them a member.

An archived workspace opens in a transaction that the database keeps read only. `begin_even_archived` is the one exception, used only to reopen or close it. A trigger on `tenants` lets the application make only the moves that belong to an owner (D-170).

People see each other's accounts only through a workspace they share. The policy `fellow_members` on `users` shows the open workspace its active and suspended members. When a membership ends, the workspace keeps a copy of the name and address, and sees nothing else of that person from then on.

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
| Separate logins; the application refuses a privileged one. Users, tenants, memberships, their roles, the audit trail and jobs, under forced policies. Confirmed access through `TenantTx`. TEN-1 to TEN-7 pass. TEN-2 covers all 27 endpoints inside a workspace: outsiders get "not found" at each, and another workspace gets "not found" for each of the 11 that name a record, taken from the table of all endpoints | Platform and public roles |

Isolation is not complete until every endpoint passes TEN-2 and the [review](../08-quality-assurance/TENANT_ISOLATION_REVIEW.md) of P03-M8 is signed off (D-033). An outside specialist reviews again before real customer data (GAP-033).

## Acceptance criteria

- **TEN-1** An automated test lists all tables and fails if a tenant table lacks row-level security, forced security, a policy or `tenant_id`.
- **TEN-2** Every tenant endpoint has a test in which tenant B tries to read, change and delete tenant A's data.
- **TEN-3** With no tenant set, the application role reads zero rows.
- **TEN-4** Writing a row for another tenant fails at the database.
- **TEN-5** A foreign key cannot connect rows of two tenants.
- **TEN-6** Alternating tenants on a one-connection pool shows no carry-over.
- **TEN-7** The application refuses to start with a privileged role.
