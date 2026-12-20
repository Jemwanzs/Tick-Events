# Database architecture

**Status:** PostgreSQL, versioned migrations and tenant isolation are Approved (P001 §4). The details are Proposed. Phase 01 added the logins and one `system_info` table; P03-M1 added people, tenants and memberships. The ticketing and admission SQL here is illustrative and untested.

## Conventions

| Topic | Rule |
|---|---|
| Primary keys | UUID version 7, so that indexes stay compact. Ids made by one process sort in the order they were made |
| Public references | Separate human-readable numbers, such as event and order numbers. Never used as authority |
| Tenant key | `tenant_id` on every tenant-owned table; see [MULTI_TENANCY](MULTI_TENANCY.md) |
| Instants | `timestamptz`, in UTC |
| Local event time | The instant plus an IANA timezone name |
| Money | `bigint` minor units plus a `char(3)` currency code |
| Percentages | Integer basis points |
| States | `text` with a check constraint, easier to change than a database enum |
| Custom form answers | `jsonb`, validated against a stored form version |
| Deletion | State change or anonymization for business records; no silent hard deletes |
| Constraint and index names | `<table>_<columns>_<kind>`, with kind `pkey`, `fkey`, `key`, `check` or `idx`, as PostgreSQL itself does |
| Foreign keys | Always declared and indexed. `ON DELETE RESTRICT` unless a child row has no meaning alone |
| Audit columns | `created_at`, `updated_at`; who did what goes to the audit log |

Human-readable numbers such as `EVT-KE-000128` reveal volume if they are sequential per platform. Scope them per tenant, or randomize them (D-221).

## Integrity

- Foreign keys between tenant tables include the tenant: `(tenant_id, event_id)` references `events (tenant_id, id)`. PostgreSQL foreign key checks bypass row-level security, so a plain key could link rows from two tenants.
- Check constraints enforce non-negative amounts and quantities, valid states and valid date order.
- Unique constraints enforce idempotency keys, provider transaction references and admission codes.

## Concurrency

**Ticket stock.** A conditional update prevents overselling:

```sql
UPDATE ticket_categories
   SET held = held + $qty
 WHERE tenant_id = $tenant AND id = $category
   AND held + sold + $qty <= capacity
RETURNING id;
```

No row returned means not enough stock. A background job releases expired holds. Orders with several categories lock them in a fixed order to avoid deadlocks.

**Admission.** The entitlement row is the single point of truth:

```sql
UPDATE admission_entitlements
   SET entries_used = entries_used + 1
 WHERE tenant_id = $tenant AND id = $entitlement
   AND status = 'active' AND entries_used < entries_allowed
RETURNING entries_used;
```

The same transaction inserts the admission record. A unique `(tenant_id, device_id, scan_id)` lets a scanner safely retry after a lost response. Without it, the retry would wrongly show "already used".

**Payments.** A unique `(provider, provider_transaction_id)`, together with a row lock on the payment, makes repeated callbacks harmless.

## Ledger

Append-only, balanced entries. The application role has no `UPDATE` or `DELETE` rights on ledger or audit tables. See [FINANCIAL_INTEGRITY](../05-functional-modules/FINANCIAL_INTEGRITY.md).

## Migrations

0. A new server is prepared once with [bootstrap.sql](../../backend/database/bootstrap.sql), run by an administrator. It creates the logins and the database. Each migration then grants the application login only what it needs.
1. Forward-only, versioned files in `backend/migrations/`, named `NNNN_short_description.sql` and numbered without gaps. If two branches take one number, the later merge renumbers. A merged migration is never edited.
2. Run by a dedicated role as a pre-deploy step. A failure stops the release.
3. Compatible with the version already running: add first, backfill, switch, then remove in a later release.
4. Large index builds use `CONCURRENTLY`, in their own migration outside a transaction.
5. Set a lock timeout, so a migration cannot block live traffic indefinitely.
6. CI applies all migrations to an empty database. From the first release, it also applies new ones to the previous schema.
7. Row-level security binds the migration login too. A migration that changes existing tenant rows lifts `FORCE` on that table and restores it in the same transaction.
8. Reverting means a new corrective migration. Recovery from data loss uses backups.
9. A function never takes or returns a whole table row. PostgreSQL then refuses later changes to that table, and newer versions refuse more than older ones. A test checks this.

## Indexes and growth

Tenant tables index `tenant_id` first. Add other indexes for real queries and confirm them with `EXPLAIN`. Admission and audit tables grow fastest. Consider partitioning by time after measurement, not before.

## Connection handling

- One pool per process. `DATABASE_MAX_CONNECTIONS` limits its size and `DATABASE_CONNECT_TIMEOUT_SECONDS` limits the wait for a connection, so requests fail clearly during an outage.
- The pool reconnects by itself. Nothing needs a restart after an outage.
- Outside development, the address must include `sslmode=verify-full` unless the traffic stays on the host's encrypted private network.
- A business operation uses one transaction, opened in the service layer. Never call an outside service while a transaction is open. Retry only errors that PostgreSQL marks as safe to retry.

Tenant context is set per transaction, which works with transaction-mode connection pooling. Test SQLx prepared statements before placing a pooler in between.

## Environments

Separate databases for development, staging and production. Production data is never copied to another environment. Test data is generated.
