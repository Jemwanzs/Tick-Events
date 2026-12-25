# Tenant isolation review

**Status:** Approved 2026-12-24 by the platform owner as reviewer of record (D-034), with no findings beyond F-1 and F-2. Prepared in P03-M8 for criterion P03-A8 (D-033). An outside specialist reviews again before real customer data is stored in `production` (GAP-033).

## What is being reviewed

Each organizer workspace is a tenant. One workspace must never see, change or learn about another's people, roles, invitations or history. That is the promise this review checks.

The design is in [MULTI_TENANCY](../04-architecture/MULTI_TENANCY.md) and [ADR 0005](../adr/0005-tenant-isolation.md). In short, two layers each stop a leak on their own:

1. **The API** works out the workspace from the signed-in person's membership on every request. It never trusts a workspace named by the browser without checking that membership.
2. **The database** refuses rows of any other workspace, even if the API asked for them by mistake. Every workspace table carries `tenant_id`, and PostgreSQL row-level security, forced and with one policy per table, hides every row whose `tenant_id` is not the open workspace.

A request for another workspace's record answers "not found", never "forbidden", so even its existence stays hidden.

## How to review

You do not need to read code. For each item below, look at the evidence and answer yes or no. Write down any "no" or anything that seems odd, as a question. Where a question needs code, I answer it in this document with the place in the code.

### 1. The automated proof passes

| Check | Where to look | Expected |
|---|---|---|
| Every check passed on the latest merge to `main` | GitHub, the repository's **Actions** tab, the newest run on `main` | All jobs green, including `backend`, which runs the isolation tests against a real PostgreSQL |
| The isolation tests exist and ran | In that run, open `backend`, then the step that runs the tests, and search for `ten_` | Tests named `ten_1` to `ten_6`, each `ok`. TEN-7's tests are in `database.rs` and have plain names |

What each test proves:

| Test | Proves | Where |
|---|---|---|
| TEN-1 | Every table in the database is either a workspace table with `tenant_id`, forced row-level security and a policy, or is named in the list in section 2 with its reason. A new table that forgets this fails the build | `backend/crates/server/tests/integration/tenancy.rs`, `ten_1_every_table_is_isolated` |
| TEN-2 | Another workspace's rows cannot be read, changed or deleted, in the database and through the API. Through the API: someone in workspace South, at South's own address, asks for each of North's records. All **eleven** endpoints that name a record answer "not found". The list comes from the table of all endpoints, so a new endpoint cannot be left out | `tenancy.rs`, `ten_2_…`; `workspaces.rs`, `ten_2_records_of_another_workspace_do_not_exist_here` |
| TEN-2, outsiders | Someone who belongs to no workspace gets "not found" at **every one of the 27** endpoints inside a workspace, and someone without the right gets "not allowed" | `workspaces.rs`, the test that walks `ENDPOINTS` |
| TEN-3 | With no workspace open, the application sees nothing | `tenancy.rs`, `ten_3_…` |
| TEN-4 | A row cannot be written for another workspace, or moved to one | `tenancy.rs`, `ten_4_…` |
| TEN-5 | A link between records cannot join two workspaces | `tenancy.rs`, `ten_5_…` |
| TEN-6 | A database connection used for one workspace and then another carries nothing over | `tenancy.rs`, `ten_6_one_connection_carries_nothing_over` |
| TEN-7 | The application refuses to start if its database login could skip these rules | `database.rs`, `a_login_that_could_take_on_a_bypassing_role_is_refused` and the tests beside it |

In the browser, `workspaces.spec.ts` also checks that nothing of one workspace shows in another, in one tab or several, and that someone let out stops seeing it at once (REG-41).

### 2. The tables outside workspace isolation are right

These sixteen tables are deliberately not workspace tables. **Check that none of them should belong to one workspace.** If one should, that is a finding.

| Table | Why it is not a workspace table | Who can see a row |
|---|---|---|
| `users` | A person may belong to several workspaces | The person; members of a workspace they share, and only while they share it |
| `user_passwords`, `user_factors`, `recovery_codes` | A person's own password hash, authenticator app and recovery codes | The person, through sign-in only |
| `sessions`, `devices`, `account_events` | A person's own sign-ins and account history | The person |
| `email_changes`, `email_tokens` | Links sent to a person | Whoever holds the link |
| `staff_roles`, `platform_events` | SyncScore staff and the platform's own history | Staff only; no workspace |
| `jobs` | Background work such as emails; some belong to a person alone | Only the queue. The database lets a request add a job only for its own person and workspace |
| `tenants` | The workspace itself | Its own members, by its id |
| `rate_limits`, `system_info`, `_sqlx_migrations` | Counters, the product name, migration history | Nobody's data |

### 3. The ways across workspaces are the intended ones

Some paths must cross workspaces. **Check that each is something you want, and that nothing is missing.**

| Path | What crosses | Limit |
|---|---|---|
| A person's list of workspaces | Their own memberships | Only while no workspace is open |
| Accepting an invitation | Someone not yet a member reaches one workspace | Only with the link's secret, only for the invited, confirmed address, once, within 7 days |
| Fellow members | Names and addresses of people in the same workspace | Only while both are members. After someone leaves, the workspace keeps only the name and address it had. Proved by `people.rs`, `people_are_visible_only_to_their_workspaces` |
| Staff | SyncScore staff read their own roles and the platform's history | No workspace data at all yet; the console is Phase 04 |
| Signing in | Finding one account by what was typed | Sees that one account only, and no workspace |

### 4. A workspace in trouble locks the door

| Situation | Expected | Proved by |
|---|---|---|
| A member is suspended or removed | Their next request is refused, also with a session that was already open | `people.rs`, `suspending_pauses_and_removing_ends_a_membership` |
| A workspace is suspended or closed | Nobody opens it, whatever they had open | `tenancy.rs`, `only_an_active_member_of_an_active_workspace_gets_in`; `governance.rs`, `only_staff_open_restrict_and_suspend` |
| A workspace is archived | It opens read only; the database refuses every change except an owner reopening or closing it | `governance.rs`, `an_owner_archives_reopens_and_closes`, and the trigger in migration 0010 |
| Every workspace requires two-step sign-in (D-288) | A member without it cannot open, create or join one | `governance.rs`, `every_workspace_requires_two_step_sign_in`; `people.rs`, `a_new_person_joins_with_the_offered_roles` |

## Findings of this review

| # | Finding | Severity | Resolution |
|---|---|---|---|
| F-1 | The test in which another workspace asks for North's records named eight endpoints. Two newer ones had no such test: signing a member out, and answering or withdrawing an offer of ownership. The database would still have refused them, but CLAUDE.md requires a test for every endpoint | Test gap; no leak | Fixed in P03-M8: the test now takes its endpoints from the table of all endpoints, covers all eleven that name a record, and fails if a new one names a record it cannot fill in |
| F-2 | MULTI_TENANCY said TEN-2 covered "sixteen endpoints". There are 27 inside a workspace now | Documentation out of date | Corrected |

## What this review does not cover

An outside specialist, who did not build Tick'Events, should look at these before real customer data goes into `production` (GAP-033, RAILWAY_DEPLOYMENT):

- Reading every row-level security policy and trigger in the migrations, looking for a case the tests do not try.
- Trying to break in from outside: a penetration test of the hosted API.
- The database logins in `production` on Railway: that the application's login has no bypass there too.
- Paths that do not exist yet: the public marketplace, attendees, payments and scanners (Phases 05 to 11). Each brings its own isolation tests when it is built.

## Sign-off

The reviewer answers each item above, and writes "Approved" or lists the findings, in the pull request or in a message. The decision log records it, and P03-A8 is met for Phase 03.

**Signed off:** the platform owner approved this review on 2026-12-24 (D-034).
