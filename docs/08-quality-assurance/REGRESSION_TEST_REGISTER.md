# Regression test register

**Status:** Current. Phase 01 and 02 checks are active.

This lists behaviours that must never break. Once verified, each stays in the suite permanently. Removing one needs product owner approval.

## Planned permanent checks

| ID | Behaviour | Criteria | Active from | State |
|---|---|---|---|---|
| REG-01 | Browser, API and database stay connected, and outages are reported correctly | P01-A2, P01-A3 | P01 | Active. The original check passed in CI; the outage checks run in the browser tests |
| REG-02 | Tenant isolation holds for every table and endpoint | TEN-1 to TEN-7 | P03 | Active for tables (`tenancy.rs`, `database.rs`) and endpoints (`workspaces.rs`) |
| REG-03 | Revoked access stops at once | S-5 | P03 | Planned |
| REG-04 | Audit and ledger records cannot be altered | S-6, FIN-E | P03, P09 | Active for audit (`audit.rs`); ledger in P09 |
| REG-05 | Private events stay private | FR-MKT-002 | P07 | Planned |
| REG-06 | Tickets are never oversold | TKT-1 | P08 | Planned |
| REG-07 | Confirming twice issues once | TKT-5 | P08 | Planned |
| REG-08 | Only verified payments succeed | PAY-1 to PAY-4 | P09 | Planned |
| REG-09 | Ledger balances | FIN-A | P09 | Planned |
| REG-10 | Refunds never exceed payment | FIN-D | P09 | Planned |
| REG-11 | One entitlement admits once under simultaneous scans | ACC-1 | P10 | Planned |
| REG-12 | A retried scan returns the original result | ACC-2 | P10 | Planned |
| REG-13 | No page-level horizontal scroll at matrix widths | RSP-1 | P02 | Active |
| REG-14 | Approved colour pairs keep their contrast | A11Y-3 | P02 | Active |
| REG-15 | Every layout survives doubled text, can be walked by keyboard with focus in sight, and keeps its meaning in high-contrast mode | RSP-6, A11Y-1, A11Y-2 | P02 | Active (`reach.spec.ts`) |
| REG-16 | Limits on attempts hold under parallel requests, and delays end | SEC-007 | P03 | Active (`limits.rs`, `accounts.rs`) |
| REG-17 | A saved job runs once, survives a dead worker, stays in its tenant, and a failure stays visible | ADR 0007 | P03 | Active (`jobs.rs`) |
| REG-18 | No address, password, link or session value reaches the logs | S-9 | P03 | Active (`logs.rs`) |
| REG-19 | An ended or expired session fails on the next request, and nobody reaches another person's | S-5 | P03 | Active (`accounts.rs`) |
| REG-20 | No answer shows whether an address has an account | P03-A5 | P03 | Active (`accounts.rs`) |
| REG-21 | Links work once, in time and for their purpose; a stranger cannot prepare an account for someone else; recovery ends every session, even one starting at that moment | SEC-005 | P03 | Active (`accounts.rs`) |
| REG-22 | Changes are accepted only from our own pages | P03 plan | P03 | Active (`accounts.rs`) |
| REG-23 | No way in skips the second step, and no code works twice | SEC-004 | P03 | Active (`second_step.rs`) |
| REG-24 | Sensitive changes need a recent proof of identity | SEC-004 | P03 | Active (`second_step.rs`, `workspaces.rs`) |
| REG-25 | A new device is told once; a session outlives the browser only when asked; signing out everywhere includes this session | SEC-005 | P03 | Active (`devices.rs`) |
| REG-26 | An address changes only with a confirmed identity and the link sent to it, voids older links, and never shows whether an address is taken | SEC-017 | P03 | Active (`devices.rs`) |
| REG-27 | An invitation works only for its address, once, in time, and while its sender may still give what it offers | FR-USR-001 | P03 | Active (`people.rs`) |
| REG-28 | A suspended or removed member is out at the next request, nobody acts on someone above their own rights, and the last owner stays | FR-USR-001 | P03 | Active (`people.rs`) |
| REG-29 | Ownership moves only when both people act, and whatever happens at once someone owns the workspace | FR-USR-001 | P03 | Active (`governance.rs`) |
| REG-30 | Only an owner archives, reopens or closes, and the application cannot undo what staff imposed | FR-USR-001 | P03 | Active (`governance.rs`) |
| REG-31 | A required two-step sign-in and a sign-out count from the next request, and only in that workspace | FR-USR-001 | P03 | Active (`governance.rs`) |
| REG-32 | Staff and workspaces never share an account, staff always have two-step sign-in, and the application cannot appoint staff | SEC-004 | P03 | Active (`staff.rs`) |
| REG-33 | Only staff learn that staff routes exist, each role reaches only what it allows, and staff sessions are short | SEC-004 | P03 | Active (`staff.rs`) |
| REG-34 | A new authenticator app takes over without a moment in which the password is enough | SEC-004 | P03 | Active (`second_step.rs`) |
| REG-35 | A person creates, confirms, uses and recovers an account in the browser, at 320 and 1280px, in both themes and by keyboard | P03-A4 | P03 | Active (`account.spec.ts`, `account.test.tsx`) |
| REG-36 | A normal build has no account pages while the API is not hosted | P03-A6 | P03 | Active (`account.spec.ts`, `check:developer-text`) |
| REG-37 | With production settings the images take no traffic before the migrations, save an account through the web server and keep it through restarts | P006A §7 | P03 | Active (`container` job in `ci.yml`) |
| REG-38 | A person changes password and email address, turns two-step sign-in on and off, and ends sessions in the browser, at 320 and 1280px, in both themes and by keyboard | SEC-004, SEC-017 | P03 | Active (`security.spec.ts`, `security.test.tsx`) |
| REG-39 | A scanner reads the drawn QR code as the address for the app | SEC-004 | P03 | Active (`qr-code.test.tsx`) |
| REG-40 | A person creates a workspace and invites someone, who registers and joins; members are suspended, restored and removed, at 320 and 1280px | P03-A9 | P03 | Active (`workspaces.spec.ts`, `workspace.test.tsx`) |
| REG-41 | Nothing of one workspace is shown in another, in one tab or several, nor to someone who was let out | Tenant isolation, 9 | P03 | Active (`workspaces.spec.ts`, `workspace.test.tsx`) |
| REG-42 | A role is made with only permissions its maker holds; a member gets a role until a time in the person's own zone; ownership is offered and accepted, at 320 and 1280px, in both themes | P03-A10 | P03 | Active (`workspaces.spec.ts`, `workspace.test.tsx`, `values.test.ts`) |
| REG-43 | A workspace is renamed, archived, reopened and closed, its history says so in words, and its security page shows real figures, at 320 and 1280px, in both themes; every recorded action and field has words | P03-A10, P004 §34, §35 | P03 | Active (`workspaces.spec.ts`, `workspace.test.tsx`) |

## From defects

| Bug | Test | Added |
|---|---|---|
| Found before merge, P02-M11 | A focused field stays clear of the save bar, in three browsers (`editing.spec.ts`) | 2026-12-16 |
| Found before merge, P03-M10: the migration applied on PostgreSQL 17.5 and not on the newer 17 in CI | No function is tied to the shape of a table (`database.rs`) | 2026-12-19 |
| BUG-002 | Ids made at the same instant keep their order (`core/src/id.rs`) | 2026-12-20 |
| Found on PR #38: WebKit audited a dialog halfway through its fade-in | Every accessibility check waits for fades to end (`checks.ts`) | 2026-12-21 |
| Found in the P03-M8 isolation review (F-1): two endpoints naming a record had no test from another workspace | The test takes every endpoint that names a record from the table of all endpoints, and fails on one it cannot fill in (`workspaces.rs`, `ten_2_records_of_another_workspace_do_not_exist_here`) | 2026-12-23 |
<<<<<<< HEAD
| Found taking the Phase 03 screenshots: the list of browsers on the security page was narrower than the cards above it | The list is as wide as its section (`security.spec.ts`) | 2026-12-24 |
=======
>>>>>>> origin/main
