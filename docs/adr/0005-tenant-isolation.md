# 0005. Isolate tenants with shared tables and forced row-level security

- **Status:** Accepted
- **Date:** 2026-12-17
- **Decision ID:** D-103
- **Approved by:** Product owner, owner message 2026-12-17 (D-027)
- **Requirements:** SEC-001

## Context

One organizer must never reach another's data, even when a query forgets its filter. The options and the reasons for shared tables are in [MULTI_TENANCY](../04-architecture/MULTI_TENANCY.md#recommended-approach).

## Options

| Option | Benefits | Drawbacks |
|---|---|---|
| Shared tables, row-level security | One schema; the database refuses what the code forgets | Every new table and policy must be right |
| Schema per tenant | Clear separation | Migrations slow down with every tenant |
| Database per tenant | Strongest | Expensive at small scale |

## Decision

Shared tables with `tenant_id`, forced policies and an unprivileged login. Each transaction names the person and, inside a workspace, the tenant. In code, tenant rows are reached through `TenantTx`, which opens only after it has confirmed an active membership in that same transaction.

A person may list their own memberships, but only while no workspace is open. If both rules applied at once, a member's other workspaces would appear among the rows of the open one.

## Consequences

- A query outside a `UserTx` or `TenantTx` sees no rows. This looks like missing data, not an error.
- Policies are forced, so they bind the migration login too. A later migration that changes tenant rows must lift `FORCE` on that table and restore it in the same transaction.
- The application receives rights column by column. No key or `tenant_id` can be updated.

## Security, tenancy and money

The database cannot tell a genuine tenant setting from a wrong one: code that set it without checking membership would be believed. So `TenantTx` is the only place that sets it for a person. Background jobs get their own route in P03-M3. No effect on money.

## How it will be checked

TEN-1 to TEN-7 run on real PostgreSQL in CI. TEN-1 reads the schema, so a new table without isolation fails the build, and a second test proves that it detects each kind of fault. Someone who did not build this reviews it in P03-M8.

## Revisit when

A customer contractually needs a separate database, or measured query times suffer from the policies.
