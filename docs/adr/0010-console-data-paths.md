# 0010. Reach workspace data from the console only through narrow, named and audited paths

- **Status:** Accepted. Design rule 5 is approved (D-032); the detail below is D-188, approved 2026-12-24 (D-036)
- **Date:** 2026-12-24
- **Decision ID:** D-188
- **Approved by:** Product owner (D-036)
- **Requirements:** P004 §8, P005 §5, §7, §12, §28, P04-A1, P04-A6, P04-A11

## Context

The console has to read across workspaces: a tenant register, Organizer 360, the register of people, support cases. Tenant isolation in this product rests on forced row-level security (ADR 0005). P004 §8 forbids a general way round it. Staff work already runs in its own transaction (`StaffTx`), which sets `app.staff` and confirms a staff role, and `acting_as_staff()` is true only inside it.

## Options

| Option | Benefits | Drawbacks |
|---|---|---|
| Add `OR acting_as_staff()` to the policies of tenant tables | Little code | A general bypass: any staff query sees every column of every workspace |
| A separate login or database role for the console with `BYPASSRLS` | Simple queries | The same bypass, now one stolen login away; refused at startup today |
| A named database function for each console read or change, returning only the columns it needs, and writing a record where it reveals personal data | Each path is reviewable and testable on its own; masking is in the database | More functions to write and review |

## Decision

Named functions. Each one:

1. refuses unless `acting_as_staff()` is true;
2. does one job, such as listing workspaces or showing one workspace's summary, and returns named columns, with personal data masked unless the call is a reveal;
3. records a reveal in `platform_events` with the actor, the target, the reason and the request number;
4. is listed in the [data dictionary](../04-architecture/DATA_DICTIONARY.md) and in the isolation suite.

The Rust layer checks the permission (ADR 0009). The database checks that the call comes from a staff transaction. The permission map stays in code, where tests read it. Platform-owned tables, such as markets, plans and settings, have no `tenant_id`. Staff read them under a policy on `acting_as_staff()`, and change them only through the code paths of their module. Staff never sign in as a customer (P005 §28, D-217). Time-limited support access is visible to the workspace and arrives with support cases.

## Consequences

- No policy on a tenant table mentions staff. TEN-1 can test this: a new policy that does fails the build.
- A console screen that needs a new field needs a reviewed change to its function. That is slower, and it is the point.
- Functions run as their owner and are created by migrations. Each one sets `search_path` and is granted to the application login only.

## Security, tenancy and money

This is the console's tenancy boundary. It also limits what a stolen staff session can read: masked summaries, with every reveal recorded. No effect on money.

## How it will be checked

From P04-M3, the isolation suite runs against each console function: refused outside a staff transaction, refused to a customer session, masked by default, and every reveal recorded. A schema test fails if a tenant policy mentions `acting_as_staff`.

## As built (P04-M3 part 1)

Migration 0017 adds the first four functions: `console_tenants()`, `console_tenant_people(tenant)`, `console_tenant_owners(tenant)` and `console_reveal_owner_email(tenant, owner, reason, event, request)`. They run as the schema's owner, which row-level security binds too, so that login gets `owner_read` policies on `tenants`, `memberships`, `membership_roles`, `invitations` and `users`; the isolation test ignores policies for that login. An aggregate always answers with one row, so `console_tenant_people` checks the staff transaction in `HAVING`. `tenant_register.rs` checks each function outside a staff transaction, from a customer's own and workspace transactions, masked by default and recorded on a reveal; `tenancy.rs` lists the four by name (D-198).

## As built (P04-M3 part 2)

Migration 0018 adds `console_set_tenant_state(tenant, from, to, kind, reason, approval, event, request)`, the first function that changes workspace data. It makes two moves only: active or restricted to suspended, with the kind `security` or `administrative`, and suspended to active, without a kind. The schema's owner gets an `owner_change` policy on `tenants`, `owner_record` on `audit_events` for rows with no actor, and `owner_notice` on `jobs` for workspace emails only. `tenant_states.rs` checks that it changes nothing outside a staff transaction or from a customer's workspace transaction, refuses every other move, and changes nothing when the workspace is not in the state given; `tenancy.rs` lists it by name with the other four (D-199).

## As built (P04-M3 part 3)

Migration 0019 adds `console_create_tenant`, `console_invite_tenant_owner` and `console_tenant_owner_invitation`, and an internal `invite_tenant_owner` that only they call and the application cannot. The schema's owner gets `owner_create` policies on `tenants`, `invitations` and `invitation_roles`, `owner_change` on `invitations`, `owner_read` and `owner_remove` on `invitation_links`, and `owner_read` on `platform_events` so that a retry finds the first workspace. `tenant_creation.rs` checks that the functions do nothing outside a staff transaction or from a customer's workspace, that the application cannot write an invitation without a sender, and that a creation failing part-way leaves no workspace or invitation; `tenancy.rs` lists the three by name (D-291).

## As built (P04-M3 part 4)

Migration 0020 adds `console_users`, `console_user_memberships`, `console_user_security`, `console_reveal_user_email`, `console_set_user_status` and `console_end_user_sessions`, the first functions that read or change accounts for staff. The schema's owner gets `owner_change` on `users`, `owner_read` and `owner_remove` on `sessions`, `owner_read` on `passkeys`, `owner_record` on `account_events`, and `owner_account_notice` on `jobs` for account emails only. The status function makes two moves only, and never on a staff account. `people_register.rs` checks that each function answers nothing outside a staff transaction or from a customer's workspace, never changes a staff account, and leaves workspace memberships and the workspace's own history alone; `tenancy.rs` lists the six by name (D-292).

## Revisit when

The number of console functions makes review slower than the risk they guard against, or a reporting need cannot be met by named summaries (P14).
