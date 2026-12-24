# Phase 03 plan: authentication, multi-tenancy, identity and security

**Status:** Approved 2026-12-17 (D-027), with the decisions marked "with this plan". P03-M1 merged (pull request #20). P03-M2 merged (pull request #21). P03-M3 merged (pull request #22). P03-M4 merged (pull request #23). P03-M5 merged (pull request #26). P03-M6 merged (pull requests #27 and #29). P03-M9 merged (pull requests #30 and #31). P03-M10 merged (pull request #32). P03-M7 merged (pull requests #33 and #36). P03-M11 merged (pull requests #37, #40 and #41). P03-M8 built: the isolation review is approved and merged (pull request #42, D-034); the [completion report](PHASE_03_REPORT.md) is awaiting approval. **Extended on 2026-12-17 by Development Prompt 004 (D-030):** invitations, user management, custom roles and the platform owner boundary join this phase, with D-136 to D-145 approved (D-031); see the [amendment](#amendment-development-prompt-004), which applies where it differs from the text above it. D-231 approved (D-028); approvals and the email provider settled (D-029). Requested by P003 §34 L; scope follows the [roadmap](DEVELOPMENT_ROADMAP.md#p03-authentication-tenancy-and-security).

## Objective

People can create an account and sign in safely, belong to one or more workspaces, and do only what their role allows. The database itself keeps workspaces apart, and tests prove it, before any business data exists.

## Scope

**In:** registration, email verification, sign-in and sign-out, password recovery, authenticator-app codes with recovery codes, sessions a person can see and end, workspaces (name only), memberships, default roles and permissions, row-level security, audit trail, rate limits, an email adapter, the background worker, and the screens for all of these.

**Out:**

| Left out | Belongs to |
|---|---|
| Organizer onboarding, workspace settings, invitations by email | P05 |
| Platform staff accounts and the owner console | P04 |
| Attendee sign-in with a personal link and code (D-229) | P08 |
| Scanner devices and agents | P10 |
| Social sign-in, single sign-on, custom roles, SMS codes | Not planned yet |
| Passkeys | After P03; the factor table leaves room for them |

## Approvals needed first

Approving this plan approves the decisions marked "with this plan".

| Decision | Recommendation | Needed |
|---|---|---|
| D-103 Tenant isolation | Shared tables, `tenant_id`, forced row-level security, unprivileged login | With this plan |
| D-111 Sessions | Kept on the server; the browser holds a random value in a secure cookie | With this plan |
| D-112 Background jobs | A queue in PostgreSQL; no Redis | With this plan |
| D-116 Roadmap adjustments | The eight in the [roadmap](DEVELOPMENT_ROADMAP.md#recommended-sequencing-adjustments). Number 1 puts email and the worker in this phase | With this plan |
| D-129 Breached-password check | A list of common breached passwords kept on our server, so nothing about a password leaves it | With this plan |
| D-130 Session limits | Sign out after 12 hours unused and after 7 days at most; stricter for platform staff in P04 (30 minutes and 12 hours) | With this plan |
| D-231 Default roles | The matrix in [ROLES_AND_PERMISSIONS](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md). The second approver for solo owners can wait until refunds (P09) | Before P03-M5 |
| D-216 Email provider | Resend, chosen by the owner (D-029). Needs a domain (DEP-009); its free plan may be enough at first | Before real email is sent |
| New Rust libraries | Password hashing (Argon2id), one-time codes, encryption, email. Each is submitted under the [dependency policy](DEPENDENCY_POLICY.md) before use | In the milestone that needs it |

**Not needed to build and test this phase:** Railway changes. Everything runs locally and in CI. Hosting the API and database needs its own approval, with D-107, D-119 and D-203 settled.

## What the live site shows

Merging to `main` deploys the web app, which has no API on Railway. Sign-in pages would therefore be dead. They stay out of the normal build, behind a build setting like the one for developer pages, until the API is hosted. A CI check confirms it.

## User journeys

1. **Register:** name, email, password. The answer is the same whether or not the address is already in use; the owner of an existing account is told by email instead.
2. **Verify:** a link that works once and for a limited time, together with the chosen password. A new one can be requested.
3. **Sign in:** email and password, then a code if turned on. A wrong attempt never says which part was wrong.
4. **Recover:** a link by email, a new password, and every other session ended. Two-step codes still apply afterwards.
5. **Turn on two-step sign-in:** scan a code or type the key, confirm with a code, and save ten recovery codes.
6. **See and end sessions:** device and approximate time of use; end one or all others. Place is left out for now (GAP-037).
7. **Create a workspace:** name only. The creator is its owner.
8. **Change workspace:** choose from a list of one's own. The address names the workspace; the backend confirms membership each time.
9. **Lose access:** a removed member, or one whose role changed, is stopped at the next request.

Each screen works at 320px, by keyboard, with password managers and paste allowed (A11Y-11).

## Data

| Table | Holds | Isolation |
|---|---|---|
| `users` | Name, email, verified time, state | Not tenant-owned: reached only for the signed-in person, or through narrow sign-in functions |
| `user_passwords` | Argon2id hash and its settings | As above; never read outside sign-in |
| `user_factors`, `recovery_codes` | Encrypted authenticator secret; hashed single-use codes | As above |
| `email_tokens` | Hash, purpose, expiry. Deleted when used | As above |
| `sessions` | Hash of the cookie value, user, created, last used, device summary. Deleted when ended; `account_events` keeps the record | As above |
| `tenants` | Name, state | Visible to its members only |
| `memberships` | Tenant, user, state | `tenant_id` with forced policies; a person may also list their own |
| `membership_roles` | Role and scope for a membership | `tenant_id`; tenant included in the foreign key |
| `audit_events` | Actor, action, target, time, request, reason, changed values without secrets | `tenant_id`; the application can add, never change or delete |
| `account_events` | The same for a person's own account. Added in P03-M2, so that `audit_events` can always require a tenant | That person; add only |
| `jobs` | Kind, tenant, payload, attempts | Sets its tenant before running; payloads hold no secrets |
| `rate_limits` | Key, window, count | Not tenant data; holds hashes, not addresses |

Roles and their permissions live in code and are checked by tests, since custom roles are out of scope. All tables follow [DATABASE_ARCHITECTURE](../04-architecture/DATABASE_ARCHITECTURE.md). The list of tables without `tenant_id` is written down, and a test fails if another one appears.

## Security controls

| Risk | Control | Proof |
|---|---|---|
| One tenant reads another's data | Membership check in the backend, and row-level security in the database, each tested alone | TEN-1 to TEN-7, S-1 |
| A route without a permission | Every route declares one or is listed as public | S-2 |
| Guessing passwords or codes | Limits by account and by address, with growing delays; no permanent lock an attacker could cause | SEC-007 tests |
| Finding out who has an account | Same answer and similar timing for every sign-in, registration and recovery | Abuse tests |
| Stolen database | Argon2id hashes; hashed tokens and sessions; authenticator secrets encrypted with a key outside the database | Database tests |
| Session fixation or theft | New value at sign-in and privilege change; `Secure`, `HttpOnly`, `SameSite`; ended sessions fail at once | S-5 |
| Forged requests from other sites | `SameSite` cookie, plus a check of the request's origin | Negative tests |
| Changed audit records | No update or delete right for the application login | S-6 |
| Secrets or personal data in logs | Types that cannot be printed, and a scan of test logs | S-9 |
| Recovery bypasses two-step sign-in | Recovery changes the password only | Abuse tests |

## Milestones

In order; each is one pull request from `main`, reviewed before the next.

| ID | Content | Done when |
|---|---|---|
| P03-M1 | ADRs for isolation, sessions and jobs; tenancy tables, policies and tenant context | TEN-1 to TEN-7 pass on real PostgreSQL |
| P03-M2 | Audit trail and rate limits | S-6 passes; limits hold under parallel requests |
| P03-M3 | Background worker and email adapter. Development keeps messages in a local folder; provider comparison for D-216 | A job survives a restart and runs once; no address appears in logs |
| P03-M4 | Accounts: register, verify, sign in, sign out, recover, sessions | S-5 and the abuse tests pass |
| P03-M5 | Roles and permissions, approval and other grants to any member (D-029), route declarations, workspaces and switching | S-1, S-2 and the role matrix pass, including refusals |
| P03-M6 | Two-step sign-in and recovery codes; confirming identity again before sensitive changes; changing the password while signed in (GAP-039) | Codes cannot be reused; bypass tests pass |
| P03-M7 | Screens for every journey, with the P02 components; password field added | Journeys pass in three browsers at 320 and 1280px, by keyboard, in both themes |
| P03-M8 | Review of the isolation design by someone who did not build it; documentation; completion report and Phase 04 plan | Findings closed or recorded; work stops for approval |

## Testing

- **Rust:** unit tests for rules; integration tests on real PostgreSQL with the unprivileged login, including a pool of one connection that alternates tenants.
- **Every tenant endpoint** ships with a test in which another tenant tries to read, change and delete.
- **Browser:** each journey end to end, with automated accessibility checks.
- **By hand:** session fixation, recovery abuse, account discovery ([SECURITY_TEST_PLAN](../08-quality-assurance/SECURITY_TEST_PLAN.md)).
- Phase 01 and 02 checks keep passing.

## Acceptance criteria

- **P03-A1** TEN-1 to TEN-7 pass, and REG-02 becomes permanent.
- **P03-A2** S-1, S-2, S-5, S-6 and S-9 pass.
- **P03-A3** SEC-001 to SEC-007 are met and traced. "Mandatory for platform staff" in SEC-004 is enforced when staff accounts arrive in P04.
- **P03-A4** Every journey above works at 320px and by keyboard.
- **P03-A5** Nothing reveals whether an email address has an account.
- **P03-A6** The normal build shows no sign-in until the API is hosted.
- **P03-A7** First-load JavaScript stays within 150 KB.
- **P03-A8** An independent review of the isolation design is complete. The platform owner reviews it from a guided [pack](../08-quality-assurance/TENANT_ISOLATION_REVIEW.md) (D-033); an outside specialist reviews again before real customer data (GAP-033).

## Risks

| Risk | Response |
|---|---|
| No domain yet | Build with local messages; real sending waits for DEP-009 |
| A table is added later without isolation | TEN-1 fails the build |
| No independent reviewer | Name one before P03-M8. A second automated review does not count as independent |
| Lost phone locks an owner out | Recovery codes; a staffed recovery process is decided in P04 |
| Argon2id slows sign-in on small servers | Measure on the host before launch and tune |

## Amendment: Development Prompt 004

Received 2026-12-17 and recorded as D-030. P004 restates Phase 03 and adds to it. P03-M1 to M4 meet the parts it repeats and are kept. Every section is mapped in the [prompt register](../10-project-governance/PROMPT_REGISTER.md#p004-section-map).

### Order of work from here

Milestone numbers stay stable, so the new ones continue after M8. They are built in this order:

| Order | ID | Content | P004 | Done when |
|---|---|---|---|---|
| 1 | P03-M5 | Roles, permissions and workspaces: the role templates, custom roles, grants and approvals to any member, an optional end time for a grant, workspace states, creating and changing workspace, a permission declared on every route | 03.5; §6, §19 to §22, §28, §36 | S-1, S-2 and the role matrix pass, including refusals. Nobody can grant more than they hold |
| 2 | P03-M6 | Account security: authenticator codes and recovery codes; confirming identity again; changing password and address; devices; sign out everywhere; profile and preferences; security notices; HTML emails; the changes to P03-M4 listed below | 03.4; §9, §12, §15 to §17, §30, §32, §33 | Codes cannot be reused; bypass tests pass; each notice is sent once |
| 3 | P03-M9 | People: invitations, the user register, suspending and restoring members, history, ownership transfer, two-step sign-in required by a workspace | 03.6; §18, §24, §25, §27 | Every invitation scenario of P004 §41 passes; the last owner cannot leave |
| 4 | P03-M10 | Platform boundary: staff roles kept apart from workspaces, a command that creates the first owner, required two-step sign-in, shorter sessions, staff audit trail | 03.7; §26, §27 | A workspace owner gets 404 from every staff route; staff without two-step sign-in reach nothing |
| 5 | P03-M7 | Account screens: register, confirm, sign in, recover, two-step sign-in, My Account | §9 to §17, §30, §39 | Journeys pass in three browsers, at 320 and 1280px, by keyboard, in both themes |
| 6 | P03-M11 | Workspace screens: switcher, users, invitations, roles and permissions, workspace security | §19, §23 to §25, §35, §39 | As P03-M7; changing workspace leaves nothing of the last one behind, in several tabs too |
| 7 | P03-M8 | Independent review, regression, report with screenshots, Phase 04 plan | 03.8; §41 to §47 | Findings closed or recorded; work stops for approval |

P004 §40 starts with design and database milestones. P03-M1 to M3 did that work, with ADRs 0005 to 0007.

### What moves into this phase

| Moved | From | Reason |
|---|---|---|
| Invitations, user register, membership states | P05 | P004 §18, §24, §25 |
| Custom roles | P05 (D-132, superseded by D-138) | P004 §20, §23 |
| Staff roles, first platform owner, required two-step sign-in for staff | P04 | P004 §26 |

P04 keeps the console, the list of tenants, market profiles and feature switches. P05 keeps onboarding, business verification, branding, file storage and locale settings.

### Changes to what P03-M4 built

Small, and made in P03-M6:

- Password minimum from 12 to 15 characters (D-136). No real accounts exist, so nobody is affected.
- First name, and an optional last name and display name, in place of one name (D-137).
- A choice to stay signed in (D-143), recognized devices and a notice for new ones (D-144).
- Failed sign-ins in the account's own history (D-145).
- A hash made with older settings is replaced at the next sign-in.
- Accept the terms and privacy notice at registration, once those documents exist (GAP-040).

### Tables

P004 §7 asks to adapt its list to what exists.

| P004 table | Here |
|---|---|
| `users`, `user_profiles` | `users`. Profile columns join it in P03-M6; a second table would hold one row for each person and gain nothing |
| `user_credentials` | `user_passwords` |
| `email_verifications`, `password_reset_tokens` | `email_tokens`, with a purpose |
| `user_sessions` | `sessions` |
| `user_devices` | `devices`, P03-M6 |
| `mfa_methods`, `mfa_recovery_codes` | `user_factors`, `recovery_codes`, P03-M6 |
| `tenants`, `tenant_memberships`, `membership_roles` | `tenants`, `memberships`, `membership_roles` |
| `tenant_invitations` | `invitations`, P03-M9 |
| `roles`, `role_permissions` | For custom roles, P03-M5. The templates live in code, where tests check them |
| `permissions` | In code: a permission means something only where code checks it. The database refuses an unknown name |
| `platform_admin_assignments` | `staff_roles`, P03-M10 |
| `security_events`, `audit_logs` | `account_events` (a person), `audit_events` (a workspace) |

### Workspace states (D-142)

| State | Meaning | May go to |
|---|---|---|
| Draft | Just created. Members and settings work; nothing can be published | Pending verification, active, closed |
| Pending verification | Waiting for checks | Active, draft, closed |
| Active | Normal use | Restricted, suspended, archived, closed |
| Restricted | Works, with named limits set by staff | Active, suspended |
| Suspended | Members are stopped at the next request | Active, restricted, closed |
| Archived | Read only, by the owner's choice | Active, closed |
| Closed | No access. Data is kept until its period ends (D-215), never deleted at once | None |

Business verification, subscription, payment provider and security restriction each get their own field, added by the phase that uses it (P05, P12, P09 and P04). Which checks move a workspace from draft to active is decided with onboarding in P05. What suspension does to public pages, tickets and refunds is D-227.

The moves are enforced by the database (P03-M5). Until a workspace can be opened by its onboarding (P05) or by staff (P04), it stays a draft, and the application has no right to change the state. Archiving and closing by the owner come with P03-M9, because they need the person to confirm who they are (P03-M6).

### Decided while building P03-M5

- Inviting, listing and removing members, and reading the audit trail, are in P03-M9. P03-M5 changes what existing members may do.
- The server keeps no "current workspace": each request names it. Changing workspace is therefore not an event to record; what is done inside each one is. This also keeps several browser tabs apart.
- Changing roles should ask the person to confirm who they are. That is added to these endpoints in P03-M6.

### Decided while building P03-M6

- Two pull requests, so that each can be reviewed. The first has two-step sign-in, confirming identity, changing the password, the longer minimum and the replacement of old hashes. The second has names and preferences, changing the address, staying signed in, devices, recent activity and HTML emails.
- There is one authenticator app for each person. Moving to a new phone meant turning it off, then on. P03-M10 replaced that (D-175).
- The client draws the QR code from the secret (P03-M7). The API gives the secret as text, which people who cannot scan need anyway.
- The registered name becomes a first and a last name, with an optional display name. Language, time zone and country are optional and checked against fixed lists; only English exists so far.
- Not stored yet: a profile photo (needs file storage, P05), a mobile number (no use for it before payments), theme and date format (the browser keeps those). Accepting terms waits for their text (GAP-040).
- The first sign-in from a device is emailed; confirming an address, which signs in, is not. Wrong passwords and codes appear in the account's history; an email follows only after 5 wrong codes, at most once a day.
- A changed address is confirmed from the new address in a session of the same person, and the old address is told. Undoing it from there needs a support contact (GAP-043).
- Emails gain an HTML part with the same text, built without outside images or fonts.

### Decided while building P03-M9

- Two pull requests. The first has invitations, the register of people, suspending, restoring, removing and leaving. The second has ownership transfer, reading the audit trail, archiving and closing a workspace, two-step sign-in required by a workspace, and ending a member's sessions.
- The link of an invitation is not enough to join. The person signs in with an account whose confirmed address is the invited one. A new person therefore registers and confirms the address first, as everyone does; there is no second way to make an account.
- An invitation is worth what its sender may still do. When someone joins, the sender must still be an active member, hold `tenant.members.invite` and be able to give every role offered. Whoever sends it again becomes its sender.
- An invitation offers roles, without an end. Single rights and end dates are set afterwards on the member.
- Suspending keeps a member's roles, and restoring brings them back. Removing takes everything away; someone invited again starts with only what the new invitation offers. An invitation never lifts a suspension.
- Acting on a member follows the rule for taking rights away: nobody acts on someone who holds more than they do, only an owner acts on an administrator, and nobody on an owner (D-168). The last owner cannot leave.
- When a membership ends, the workspace keeps the name and address as they were at that moment. It sees nothing the person changes afterwards. When this is removed is open (GAP-047).
- The register shows no "email confirmed": only a confirmed address can join. Whether a member has two-step sign-in follows in the second part, for those with `tenant.security.read`. "Last active" is exact to the hour.
- Members are told by email when they are suspended, restored or removed, and when they become or stop being an administrator. Smaller changes of roles are not emailed.

Second part:

- Ownership moves only when an owner offers it and the member accepts (D-169). Everything that changes who owns a workspace holds the workspace still first, so an owner always remains, whatever happens at the same moment.
- Archiving, reopening and closing are the owner's moves (D-170). The database refuses the application every other move, such as opening a draft or lifting a suspension. Those are for staff (P04).
- A workspace can require two-step sign-in (D-171). `users.has_second_step` says whether someone has it. A trigger keeps it equal to `user_factors`, which a workspace cannot reach.
- Signing out a member ends their way into that workspace only (D-172). The right is the one for suspending.
- The history shows each record with the names of who did it and whom it was about, 50 at a time, and can be limited to one member.
- P004 §35 also names active sessions, recognized devices and failed sign-ins. They belong to a person's account, so a workspace sees none of them. Each person sees their own (P03-M6).

### Decided while building P03-M10

- Staff and workspaces are kept apart by foreign keys, and the second step of staff by a constraint. Neither depends on our code being right.
- An account that once belonged to a workspace cannot become staff, even after leaving it. A person who does both uses two accounts (D-140).
- The application only reads who is staff. A command on the server appoints the first owner (D-174). Appointing others needs the approvals of P04-M2, which will also have to design how the console writes these tables.
- Staff cannot turn two-step sign-in off, so there had to be a way to move to a new phone. It serves everyone (D-175).
- One staff permission exists, because one thing checks it. The other names of P005 §41 arrive with what they protect.
- Confirming identity again before sensitive staff changes uses what P03-M6 built. No staff change exists yet that needs it.
- Two endpoints: one's own access, and the platform's history. The register of staff, invitations and roles are P04-M2; the console is P04.

### Decided while building P03-M7

Built in two parts. Part 1: create an account, confirm the address, sign in, set a forgotten password, the profile, sign out. Part 2: the security page.

- The pages are behind the build setting `WEB_ACCOUNTS`, which only the development server and the browser tests turn on. `npm run check:developer-text` fails if a normal build carries their text, and a browser test opens each address in a normal build and finds nothing (P03-A6).
- Their text is in its own catalogue, `en.account.json`, which loads with them.
- The secret in an emailed link is taken out of the address as soon as the page opens, so it does not stay in the browser's history. Reloading the page then offers a new link.
- `/confirm-email` and `/reset-password` without a working link offer to send one. There is no separate "forgot password" page.
- A refused sign-in has one message for every reason, as the API has one answer. It mentions an unconfirmed address and offers the link again.
- Signing out reloads the page, so nothing of the person stays in its memory. When another person signs in meanwhile, open forms start afresh.
- The profile does not offer a language while there is only one, nor a photo (GAP-045) or a mobile number (not stored). The theme is chosen in the top bar and stays with the browser.
- Creating an account shows no terms or privacy notice, because none exist (GAP-040). The pages must not be switched on for the public before they do.
- Part 2 has an overview, `/account/security`, with one page each for the password, the email address and two-step sign-in, and `/account/activity`. Pages of their own, not dialogs, because a press beside a dialog closes it and would lose what was typed.
- Browsers and sessions are one list: each browser with the sessions open in it. Two lists would show nearly the same thing twice. Places are not shown (GAP-037).
- Where the API wants a confirmed identity (D-156), the page asks only when the API refuses, then repeats the request. Closing the question changes nothing.
- The secret of an authenticator app and the recovery codes exist only in the page that shows them: not in its address, the browser's storage or the store of answers.
- The QR code is drawn as an SVG in the page by `uqr`. It stays dark on light in dark mode, as scanners expect. A test reads the drawing back with another library.
- A link to a new email address works only for the signed-in person who asked. Someone who is signed out signs in first and comes back to it. Opening the page changes nothing until the button is pressed.
- What is kept of one person's security in the page's memory carries their id, so the next person in the same tab never sees it.
- A test compares the texts of "Recent activity" with what the backend records. A kind this page does not know yet is shown as "Something else changed".

### Decided while building P03-M11

Three parts. Part 1: a person's workspaces, creating one, changing between them, joining by invitation, and the registers of users and invitations. Part 2: roles and permissions, a member's rights, and handing over ownership. Part 3: the workspace's security and history, its name, archiving and closing.

- The address names the workspace (`/workspaces/<id>`), as the API does. Each tab therefore has its own, and a link can be shared with a colleague.
- Everything the page keeps about a workspace carries the ids of the person and of the workspace, and the pages start afresh when either changes. Someone who is let out stops seeing it at the next answer, also what was already loaded.
- "Not a member", "closed", "suspended" and "never existed" look the same, as the API has one answer for them.
- Menus and buttons follow the rights the API reports. They leave out what it would always refuse. The API decides every request again.
- The overview shows the state and one's own roles. It has no figures, because nothing exists yet to count.
- The registers read 50 entries at a time and show more on request. The API does not count all of them, so there is no "page 3 of 12".
- Opening an invitation changes nothing; joining takes the press of a button. Someone new registers and confirms the invited address, then opens the link again, because the link's secret is kept nowhere.
- A search for a person is not put in the address, so names and email addresses stay out of the browser's history.
- Part 2: a role's form offers only the permissions its maker holds, grouped by area. A default role cannot be changed; a custom role can be changed only by someone who holds every permission it allows.
- Part 2: a member's page reads their access from the API, which now also returns their name and status, so the page needs no second request. Roles and permissions the viewer could neither give nor take are listed, and sent back unchanged.
- Part 2: an end is given as a date and a time in the person's own time zone (their profile's, or else the device's), and is stored as an instant. An end left as it was keeps its exact instant, as the field shows minutes only.
- Part 2: an open offer of ownership shows on the overview of the member it was made to, and on that member's page for the owners. Declining or withdrawing it sends no email.
- Part 2: when the API refuses to show a page, the page says so. It no longer reads as "the service cannot be reached".
- Part 3: the history shows each record as a sentence, with what changed in words: names, states, roles and permissions added or taken away, with their ends. Ids are not shown. A test fails if the backend records an action or a field the page has no words for. Limiting it to one member puts the member's id in the address, which names nobody outside the workspace.
- Part 3: the security page shows only figures the API gives: whether two-step sign-in is required, how many active members have it, and how many are suspended. Someone without two-step sign-in is led to turn it on before they can require it.
- Part 3: settings offer only the moves the state allows (D-170): archive an active workspace, reopen an archived one, close any but a suspended or closed one. A new workspace is a draft until staff check it (P05), so it cannot be archived yet. Closing needs the name typed, not just a press.

### Added acceptance criteria

- **P03-A9** Invitations work for new and existing people, only for the invited address, once, in time, and only if the inviter may still invite.
- **P03-A10** Nobody can grant a permission they do not hold, change a protected role, or remove the last owner.
- **P03-A11** Platform rights come only from a separate assignment, made by an authorized person, and never from registration or a workspace.
- **P03-A12** A person can change their profile, password and address, and see their sessions, devices and recent security activity.
- **P03-A13** Every scenario in P004 §41 has an automated test, or a recorded reason why not.
- **P03-A14** The completion report covers P004 §47, parts A to N.

### Unchanged

The stack; no event, ticket or payment function (P004 §44); sign-in stays out of the live site until the API is hosted; nothing is deployed or bought without approval; work stops after the report.
