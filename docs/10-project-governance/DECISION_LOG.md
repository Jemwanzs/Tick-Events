# Decision log

**Status:** Current on 2026-12-18.

D-001 to D-099 are confirmed by the product owner. D-101 to D-199 are technical or process recommendations. D-201 onwards are product, commercial, legal or operational decisions. Unused numbers are not missing entries. A decision keeps its number when its status changes.

## Confirmed

Source: Development Prompt 001, received 2026-12-12.

| ID | Decision | Section |
|---|---|---|
| D-001 | Core stack: React, Vite, TypeScript, Rust, PostgreSQL, Git, GitHub, Railway. No substitution without approval | §4 |
| D-002 | Product name Tick'Events, wordmark tick'events (the approved logo of D-017 writes Tick'Events), identifier tickevents. Replaces "EventAxis" in early mockups | §3 |
| D-003 | Slogan "Create. Connect. Experience."; brand promise "Making Every Event Count." | §3 |
| D-004 | One repository and one connected product with several experiences | §3, §6 |
| D-005 | Outfit is the default font | §8 |
| D-006 | Mobile first; WCAG 2.2 AA target; light and dark themes | §7, §8 |
| D-007 | Orders, payments, tickets, attendees and admissions are separate records | §10 |
| D-008 | Registration QR codes are distinct from admission QR codes | §10 |
| D-009 | No binary floating point for money | §13 |
| D-010 | Payment success needs verified backend evidence; providers sit behind one interface | §10 |
| D-011 | Phases P00 to P15 are the planning baseline | §16 |
| D-012 | Offline admission needs its own design, risk assessment and approval | §10 |
| D-013 | Superseded by D-017. Logo concept: ticket shape with checkmark | §8 |
| D-014 | Each phase needs approval before the next begins. No push before Phase 00 approval | §2, §19 |
| D-032 | The [Phase 04 plan](../07-development/PHASE_04_PLAN.md) is approved, with D-146 to D-154, D-217 and D-227. It starts once the Phase 03 report is approved. **The owner is the only person who approves for SyncScore**; D-148 covers this, and a second person can be added later (GAP-041 closed). D-227 still needs legal advice before a real organizer is suspended | Owner messages, 2026-12-17: "approved the Phase 04 plan with D-146 to D-154, D-217 and D-227", "let us just rely on me; I am the lead of the project and solely here on the project" |
| D-031 | D-136 to D-145 approved, with pull request #24 merged. Development Prompt 005 (P005) received for Phase 04; its [text](prompts/P005.md) is kept in the repository and planned in [PHASE_04_PLAN](../07-development/PHASE_04_PLAN.md). The owner's 16-step journey (IMG-26) matches P00 to P15 one for one. Fixes address the root cause, without temporary workarounds | Owner message, 2026-12-17: "'24' Done: Then : Approved this: D-136 to D-145", "Let us also document our fifth Prompt as per our project road-map" |
| D-030 | Development Prompt 004 (P004) extends Phase 03 ([amendment](../07-development/PHASE_03_PLAN.md#amendment-development-prompt-004)), and its [full text](prompts/P004.md) is kept in the repository. Merging pull request #23 approved D-133, D-134 and D-135. Where P004 differs from an earlier approval or leaves a choice, the question is listed as D-136 to D-145 | Owner message, 2026-12-17: "Done: Then also document my 004 prompt file: so that we can continue building seamlessly from our road-map" |
| D-029 | **Approvals, assignment and email.** (1) Approvals inside a workspace go to its admins by default, and can be given to any member instead. (2) Responsibilities such as approver or reviewer are assigned to people in the system, never fixed in code. (3) Resend is the email provider (D-216). How each part is applied is in [ROLES_AND_PERMISSIONS](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md#who-approves) and [INTEGRATION_ARCHITECTURE](../04-architecture/INTEGRATION_ARCHITECTURE.md#email) | Owner message, 2026-12-17: "Default approvals to the admin of a tenant but again; approvals can be mapped to any user created", "let us be dynamic mostly in all areas", "Email provider for me is 'Resend'" |
| D-028 | The default roles and their permissions (D-231) are approved as listed in [ROLES_AND_PERMISSIONS](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md). The second approver for workspaces with one owner stays open until refunds (D-207) | Owner message, 2026-12-17: "Approved the default roles (D-231)" |
| D-027 | Phase 02 approved, with the manual screen reader, phone and Safari checks left as an open gap until the first pilot (GAP-032). Phase 03 approved under its [plan](../07-development/PHASE_03_PLAN.md), with D-103, D-111, D-112, D-116, D-129 and D-130 | Owner message, 2026-12-17: "Let us continue", after merging pull request #19, in reply to the question whether they approve exactly this. Read as yes; the owner was told so |
| D-026 | D-127 (attendee portal menu) and D-128 (organizer designs stored as choices and templates) approved | Owner message, 2026-12-17: "approve D-127 and D-128" |
| D-025 | The P02-M9 colour values are approved (D-125): the TE palette tokens in [DESIGN_TOKENS](../03-brand-and-design/DESIGN_TOKENS.md). Building continues along the roadmap with P02-M10 | Owner message, 2026-12-15: "All approved: keep building and documenting; respecting our road-map" |
| D-024 | Development Prompt 003 (P003) extends Phase 02 ([amendment](../07-development/PHASE_02_PLAN.md#amendment-development-prompt-003)). The brand has evolved: interface colours follow the TE logo's pink, magenta, orange and gold palette with near-black and ivory, superseding D-234. The P003 §5 values are a proposed baseline, subject to contrast tests and final approval (D-125). The checkmark identity stays retired (D-017). The owner has created a Railway project that deploys `main` (D-126) | Owner message, 2026-12-14 |
| D-022 | D-121 approved. The five CI checks are added as required on `main`. Claude may squash-merge pull request #3 once satisfied; other merges stay with the owner (D-020) | Owner message, 2026-12-13 |
| D-023 | All pending approvals granted: the Lucide icon set (D-122); Claude may merge pull requests #5 (P02-M3) and #6 (CI log step) once their checks pass, and delete branches already merged. Other merges stay with the owner (D-020) | Owner message, 2026-12-13: "all approval granted; fix any issue or gap" |
| D-021 | **Frontend libraries:** React Aria Components, React Intl, React Hook Form with Valibot, and Tailwind CSS. Building blocks and forms load only on the screens that use them. See [ADR 0004](../adr/0004-frontend-libraries.md) | Owner message, 2026-12-13 |
| D-020 | **Standing push policy:** Claude may push working branches and open pull requests in Tick-Events without asking each time. Only the owner merges into `main`. Force-push, deleting branches, deploying and spending still need approval each time | Owner message, 2026-12-13 |
| D-019 | The owner made the repository public. Its code and documents can be read by anyone; it stays proprietary, with no licence granted. Checks and branch rules are free on public repositories | Owner message, 2026-12-13 |
| D-018 | Phase 01 approved as complete once the CI run on `main` after pull request 2 is confirmed green. Phase 02 approved to start under [its plan](../07-development/PHASE_02_PLAN.md). Covers D-109, D-110 and D-234. Other new libraries still need approval | Owner reply, 2026-12-13 |
| D-017 | **Logo:** the "TE" monogram with the Tick'Events wordmark (IMG-25, the same file as IMG-24). Replaces the ticket with checkmark in D-013 and settles D-233. Also approved: pushing `feat/p01-brand-foundation` with fixes for its checks, and the CI check of the web image | Owner message, 2026-12-13 |
| D-016 | Phase 01 continues under Development Prompt 002 (P002), which adds a branded foundation screen, themes, a public status endpoint and deployment files. Pushing `feat/p01-foundation`, with fixes for its checks, is approved. Later work is not pushed without a new approval | Owner message, 2026-12-13 |
| D-015 | Phase 00 approved; first push to `main` approved; Phase 01 approved to start. Covers D-101, D-102, D-104, D-105, D-106, D-115 and D-117 | Owner reply, 2026-12-12 |

## Phase 01 foundation decisions

| ID | Question | Recommendation | Status |
|---|---|---|---|
| D-101 | Backend architecture and HTTP framework | Modular monolith with Axum and Tokio. Keeps stock, money and admission in simple transactions | Approved 2026-12-12 |
| D-102 | Database library | SQLx. Plain checked SQL suits row-level security and locking | Approved 2026-12-12 |
| D-104 | Repository layout | `apps/`, `backend/`, `tests/`, as in [APPLICATION_STRUCTURE](../04-architecture/APPLICATION_STRUCTURE.md) | Approved 2026-12-12 |
| D-105 | Number of frontend apps | One web app; scanner separate from P10 | Approved 2026-12-12 |
| D-106 | Node version and package manager | Node.js 24 LTS and npm workspaces | Approved 2026-12-12 |
| D-115 | API contract | OpenAPI generated from Rust, types generated for TypeScript | Approved 2026-12-12 |
| D-117 | Git workflow | One permanent branch, short-lived branches, squash merges | Approved 2026-12-12 |
| D-116 | Roadmap adjustments | Accept the eight listed in the [roadmap](../07-development/DEVELOPMENT_ROADMAP.md#recommended-sequencing-adjustments) | Approved 2026-12-17 (D-027) |

## Technical recommendations for later phases

| ID | Question | Recommendation | Needed by | Status |
|---|---|---|---|---|
| D-103 | Tenant isolation | Shared tables with `tenant_id`, forced row-level security, unprivileged role | P03 | Approved 2026-12-17 (D-027) |
| D-107 | PostgreSQL version | PostgreSQL 17 for Phase 01, because it is the version available to test against locally. Check what Railway offers and reconsider a newer major before the first staging database | First staging | Proposed |
| D-108 | Brand palette | The P001 palette, over the brand boards | P02 | Approved 2026-12-13 as the initial baseline (P002 §13) |
| D-109 | Derived and dark colours | Accept the accessible values in [DESIGN_TOKENS](../03-brand-and-design/DESIGN_TOKENS.md). In use on the foundation screen | P02 | Approved 2026-12-13 (D-018) |
| D-110 | Styling approach | Tailwind CSS over CSS variables | P02 | Approved 2026-12-13 (D-018) |
| D-111 | Sessions | Server-side sessions in secure cookies | P03 | Approved 2026-12-17 (D-027) |
| D-112 | Background jobs | PostgreSQL queue with outbox; no Redis at first | P03 | Approved 2026-12-17 (D-027) |
| D-113 | Live updates | Server-Sent Events | P10 | Proposed |
| D-114 | Admission credential format | Random value, encrypted at rest with a lookup hash | P08 | Proposed |
| D-118 | How the web app is served | A small web service running Caddy serves the files and passes `/api` to the backend privately. One origin, and the API needs no public address. Revisit with D-120. Files are prepared; nothing is deployed | First staging | Proposed |
| D-119 | Where the migration login's secret lives | Railway gives a pre-deploy command the same variables as its service, so the running API would hold it too. Prefer a separate migration service. Since 2026-12-20 CI proves that the API takes no traffic before the migrations are applied, so the two can start together | First staging | Approved with D-177 and done 2026-12-20 |
| D-120 | Public pages for search and sharing | Backend adds page details to the HTML document | P07 | Proposed |
| D-121 | Inline styles from React Aria | The content security policy blocked two fixed stylesheets that React Aria adds: instant taps on phones, and no background scrolling under a dialog on iPhones. Allow exactly those two by hash in `style-src`. `'unsafe-inline'` stays forbidden; a changed text fails the browser tests. | Before merging P02-M1 | Approved 2026-12-13 (D-022) |
| D-122 | Icon set | Lucide (`lucide-react`, ISC): one consistent line set of 24px icons with a 2px stroke, matching the icons already drawn by hand. Each icon is a separate module, so a page ships only the icons it uses. A small runtime library, so the reviewer approves it with the checklist in the pull request. The alternative was drawing our own set | Merging P02-M3 | Approved 2026-12-13 (D-023) |
| D-123 | Event times the clocks skip or repeat | When daylight saving starts, some local times never happen; when it ends, some happen twice. Forms refuse both and ask for another time, rather than guessing which one was meant. Checked with Europe/London and America/New_York | Merging P02-M4 | Approved 2026-12-13: owner merged pull request #7 |
| D-124 | Phone number checking | `libphonenumber-js` 1.13.18 (MIT) with its smaller metadata: reads numbers for every country and stores E.164, as GLOBALIZATION requires. Adds 28.4 KB compressed to screens with a phone field, and nothing to others. Its smaller metadata checks length and leading digits, not every number range. A small runtime library, so the reviewer approves it with the checklist in the pull request | Merging P02-M4 | Approved 2026-12-13: owner merged pull request #7 |
| D-125 | Revised palette values | Use the P003 §5 colours as brand colours; derive accessible shades for text, actions and focus where a value fails 4.5:1 (or 3:1 for large text and controls); keep separate semantic success, warning, error and information colours. **Proposed values, implemented in P02-M9:** Deep Magenta for light-mode links, buttons and focus; Signature Pink for dark-mode buttons with a lighter pink #FF5C93 for dark links; amber dark-mode focus; Midnight and Warm Ivory as grounds; orange-red errors. Every pair passes; the values and ratios are in [DESIGN_TOKENS](../03-brand-and-design/DESIGN_TOKENS.md#semantic-tokens-approved-d-125) | P02-M9 | Approved 2026-12-15 (D-025) |
| D-126 | Railway web service set-up. Today it runs the Vite development server (`npm run dev`), deploys every push to `main` without waiting for CI, and runs in us-west2 | Build from `apps/web/Dockerfile` (Caddy, the tested image), turn on "wait for CI", and choose the region before any database exists (D-203). Add `api` and `postgres` only with the staging approval in [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md#current-railway-project) | Now | Approved and applied 2026-12-14 (owner: "approve"). The owner turned on "wait for CI" in the dashboard |
| D-127 | Attendee portal menu | P003 §15 lists ten areas; a phone bar holds five. Proposed: My tickets, History, Messages, Support, Profile. Purchase steps are flows, not menu items | P08 | Approved 2026-12-17 (D-026) |
| D-128 | How organizer designs are stored | As choices (brand kit and template) filled from the event record, not as free drawings, HTML or CSS. One set of choices produces the page, pass and images; nothing unsafe is stored; no canvas library is needed for the MVP. A free-form editor is evaluated after the MVP. See [EVENT_DESIGN_STUDIO](../03-brand-and-design/EVENT_DESIGN_STUDIO.md) | P07 | Approved 2026-12-17 (D-026) |
| D-129 | How to refuse breached passwords | Compare with a list of common breached passwords kept on our server. The alternative, an outside lookup service, knows far more passwords but adds a dependency to every registration | P03 | Approved 2026-12-17 (D-027) |
| D-131 | HTTPS client for calling providers | `hyper` with `hyper-rustls`. Adds four small packages (MIT, Apache-2.0 or ISC), because it uses the HTTP and TLS code already in the API and the database driver. `reqwest` does the same with many more. Its cryptography, `ring`, lacks post-quantum key exchange (GAP-034) | P03 | Approved 2026-12-17 by merging pull request #22 |
| D-132 | Roles that an organizer defines | Not in P03, which has the default roles and lets single permissions marked "Grantable", and approvals, be given to any member. Add custom roles with the workspace settings in P05 | P05 | Superseded by D-138: P004 asks for them in P03 |
| D-133 | Password hashing library and breached-password list | `argon2` 0.6 from RustCrypto, the family already in use, and 72,540 entries of at least 12 characters from two SecLists files (MIT), kept as fingerprints | P03 | Approved 2026-12-17 by merging pull request #23 (D-030) |
| D-134 | Limits on attempts, and how long links last | The table in [SECURITY_ARCHITECTURE](../06-security-and-compliance/SECURITY_ARCHITECTURE.md#rate-limits-and-abuse); 24 hours to confirm an address, 1 hour to recover. Review with real traffic | P03 | Approved 2026-12-17 by merging pull request #23 (D-030) |
| D-135 | Show the place of a session? | No for now. Device and time are usually enough, and a place from a mobile network address is often wrong | Pilot | Approved 2026-12-17 by merging pull request #23 (D-030) |
| D-136 | Shortest password | 15 characters, as P004 §12 recommends for accounts without a second step, for everyone. One rule is easier to explain than two. Replaces 12 | P03-M6 | Approved 2026-12-17 (D-031) |
| D-137 | Names | P004 §9 asks for first and last name, and §31 says not to assume naming customs. First name required, last name and display name optional, so that people with one name can register | P03-M6 | Approved 2026-12-17 (D-031) |
| D-138 | Roles that an organizer defines | Build them in P03, as P004 §20 and §23 ask. A custom role can hold only permissions its maker holds. Supersedes D-132 | P03-M5 | Approved 2026-12-17 (D-031) |
| D-139 | Default roles: D-028 and P004 §21 | Take the names of P004 and keep the approved matrix: Workspace Owner, Workspace Administrator, Event Manager, Finance Manager, Marketing Manager, Admission Supervisor, Scanner Agent, Auditor. P004 adds an Event Operations Officer and does not mention Support: keep both, ten in all. The officer manages attendees and reports of assigned events, without money or exports | P03-M5 | Approved 2026-12-17 (D-031) |
| D-140 | Platform staff | The seven roles of P004 §26. A staff account belongs to no workspace: staff who also organize events use a second account. This is the one exception to "one identity per person" (P004 §4), because a mistake or theft in a customer workspace must never reach the platform | P03-M10 | Approved 2026-12-17 (D-031) |
| D-141 | Order and scope | Invitations, user management and the staff boundary move into P03, in the order of the [amendment](../07-development/PHASE_03_PLAN.md#order-of-work-from-here) | P03 | Approved 2026-12-17 (D-031) |
| D-142 | Workspace states | The seven of P004 §6 with the [moves allowed](../07-development/PHASE_03_PLAN.md#workspace-states-d-142). A new workspace starts as a draft. Other kinds of status get their own fields | P03-M5 | Approved 2026-12-17 (D-031) |
| D-143 | "Remember me" | Off by default: the session then ends when the browser closes. On: it lasts up to the 7 days of D-130. The 12 hours without use apply to both | P03-M6 | Approved 2026-12-17 (D-031) |
| D-144 | How a device is recognized | By a random value in its own cookie, kept as a hash for 180 days after last use. No fingerprinting. A cleared or private browser counts as new, and the notice says so | P03-M6 | Approved 2026-12-17 (D-031) |
| D-145 | Failed sign-ins | Add them to the account's own history, at most as often as the limits allow, with device and result but no network address. They then show under recent security activity | P03-M6 | Approved 2026-12-17 (D-031) |
| D-146 | Platform staff roles | Add Platform Compliance Administrator (P005 §13) to the seven of D-140: verification and legal documents, without money or security settings | P03-M10 | Approved 2026-12-17 (D-032) |
| D-147 | What needs a second person in the console | The list of P005 §36, as written in the [plan](../07-development/PHASE_04_PLAN.md#approvals-d-147-d-148). Containing an attack happens at once and is reviewed afterwards | P04-M2 | Approved 2026-12-17 (D-032) |
| D-148 | When SyncScore has only one person who may approve | The request waits 24 hours, every platform owner is told by email, and then the same person confirms it with the second step. The record says that no second person approved. This ends as soon as a second approver exists. It prevents a deadlock without hiding the missing check. The better answer is to name a second person (GAP-041) | P04-M2 | Approved 2026-12-17 (D-032) |
| D-149 | How percentages are stored | Whole basis points: 2.5% is 250. Exact, and fine enough for every rate discussed | P04-M5 | Approved 2026-12-17 (D-032) |
| D-150 | Order of checks for a feature, and which flag wins | Six checks that must all pass, and one order for flags, in the [plan](../07-development/PHASE_04_PLAN.md#who-may-use-a-feature-d-150) | P04-M5 | Approved 2026-12-17 (D-032) |
| D-151 | What moves into P04 | Plans, subscriptions and discounts as settings (from P09 and P12), support cases and notices inside the product (from P11), the verification queue (from P05) and the tool for legal documents (from P13). Charging, sending and customer-side steps stay where they were | P04 | Approved 2026-12-17 (D-032) |
| D-152 | Console menu | The seven groups of P005 §4 replace those of P003 §14. Modules that wait for a later phase are not shown. "Operational Exceptions" takes the place of "Payment Exceptions" | P04-M1 | Approved 2026-12-17 (D-032) |
| D-153 | When SyncScore can first use the console | Prepare a staging copy of the API and database on Railway once Phase 03 is approved, so that P04 is tried on real hosting. Costs money, so it gets its own approval with figures; depends on D-107, D-119 and D-203 | P04-M1 | Approved 2026-12-17 (D-032) |
| D-154 | Public marketplace | The owner's step 008 names the Event Design Studio and not the public event pages. Keep both in P07 as approved (D-011), since a design needs a page to appear on | P07 | Approved 2026-12-17 (D-032) |
| D-155 | May an administrator appoint people to roles that allow more than their own? | The approved matrix gives Finance and Admission Supervisor rights that an administrator lacks, and rule 1 says that nobody gives what they do not hold. Nothing conflicts today, because those rights are not built. Recommendation: keep rule 1, so that only an owner appoints to them | P09 and P10 | Proposed |
| D-156 | How long signing in, or giving the password again, counts before a sensitive change | 15 minutes. Long enough to set up an app or change several roles; short enough for a session left open | P03-M6 | Approved 2026-12-18 by merging pull request #27 |
| D-157 | Libraries and the password list for P03-M6 | `ring`, already present for TLS, encrypts the secrets of authenticator apps and works out their codes, so no library is added. With the longer minimum (D-136) the two lists of D-133 held only 11,146 entries; three SecLists files (MIT) now give 145,701 | P03-M6 | Approved 2026-12-18 by merging pull request #27 |
| D-158 | When attendee event access, attendee sessions, completion and cleanup are built | P006 puts them in P05 with test fixtures, but they name an event, and events arrive in P06. Recommendation: P05 builds phone numbers, the code engine, the text-message transport and attendee identities, and writes the completion contract with its tests ([ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md)); P06 builds access, sessions and cleanup right after its event lifecycle, against real events. Alternative: build them in P05 against test-only events, with the routes off until P06, and repeat the tests in P06 | P05 | Proposed |
| D-159 | Attendee identity model | A table of its own, `attendee_identities`, with an HMAC of the E.164 number for lookup and the number encrypted (`ring`, D-157). No row in `users`, no name, email or password. Its own sessions and cookie, checked by their own extractor, so an attendee can never reach a workspace route. Shares the limits, jobs, audit and encryption crates (P006 §49) | P05 | Proposed |
| D-160 | Phone numbers in the backend | The `phonenumber` crate (a Rust port of Google's libphonenumber, MIT or Apache-2.0), pinned, with its metadata kept in step with the browser's libphonenumber-js (D-124). The backend is the authority; the browser formats. Needs approval under the [dependency policy](../07-development/DEPENDENCY_POLICY.md) | P05-M7 | Proposed |
| D-161 | Figures for one-time codes | Six digits, 10 minutes, five attempts, a new code after 60 seconds, five an hour and ten a day per number, a ceiling per event and a daily platform budget, all as platform settings ([ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md#one-time-codes-d-161-p006-27-52)) | P05-M7 | Proposed |
| D-162 | File storage | A private bucket reached through the S3 interface, so the provider can change. The API checks type by content, size and permission, stores the key and checksum in PostgreSQL, and hands out links that last minutes. Nothing is public. Logos are re-encoded before they are shown. The provider and its cost are D-237; the client library needs approval with it | P05-M4 | Proposed |
| D-163 | Where onboarding is kept | In the draft workspace that P03-M5 already creates, with a separate `onboarding` record for progress. No onboarding table that can exist without a workspace and an owner. Creation takes a request key, so a retry returns the same workspace | P05-M2 | Proposed |
| D-164 | Organizer types and requirements | Configured in the console as part of verification (an addition to P04-M6), with versions. Onboarding first offers four groups (individual, registered business, agency, organization or institution, as in IMG-31), then the exact type of P006 §8 inside the group | P05-M2 | Proposed |
| D-165 | Workspace address | `/o/{slug}`, with the rules in the [plan](../07-development/PHASE_05_PLAN.md#workspace-address-d-165). Free to change until the first event is published | P05-M2 | Proposed |
| D-166 | Deleting temporary identities | By a job per completed event that locks each identity and checks its other access and holds in one transaction. No foreign key from orders, payments, tickets or admissions to an identity; each business record keeps its own minimal copy. Cleanup records hold counts, never numbers | P06 | Proposed |
| D-167 | Invitations to a workspace | Valid for 7 days. At most 100 a day from one person, and 5 a day from one person to the same address. The email does not name the workspace: anyone can give one any name, and could otherwise have us send their words to strangers. The page behind the link names it | P03-M9 | Approved 2026-12-19 by merging pull request #30 |
| D-168 | May an owner suspend or remove another owner? | No. An owner's place ends only by their own act: leaving while another owner stays, or handing over (second part of P03-M9). A dispute between owners then goes to Tick'Events staff (P04), instead of to whoever acts first | P03-M9 | Approved 2026-12-19 by merging pull request #30 |
| D-169 | How is a workspace handed over? | An owner offers it to an active member, who accepts. Both confirm who they are. An offer lasts 7 days, one is open at a time, and an owner can make 10 a day. Who offers chooses to stay an owner or to become an administrator. Every earlier owner is told by email | P03-M9 | Approved 2026-12-19 by merging pull request #31 |
| D-170 | Who archives and closes a workspace? | Any owner, alone, with a confirmed identity. Archiving makes it read only and can be undone. Closing is immediate and final, also for staff; the records are kept for their time (D-215). A restricted or suspended workspace cannot be archived or closed by its owner | P03-M9 | Approved 2026-12-19 by merging pull request #31 |
| D-171 | What happens when a workspace requires two-step sign-in? | It holds for every member from their next request, without a period of grace. Whoever turns it on must have it. People with `tenant.security.read` see who has it, and nothing more about it | P03-M9 | Approved 2026-12-19 by merging pull request #31 |
| D-172 | What does signing out a member end? | Their way into this workspace, until they give their password, and code, again. Their account and other workspaces are not touched: a workspace does not rule over a person's account, and does not see their devices, sessions or failed sign-ins | P03-M9 | Approved 2026-12-19 by merging pull request #31 |
| D-173 | May staff stay signed in? | No. A staff session ends when the browser closes, whatever was ticked, and after 30 minutes unused or 12 hours at most (D-130) | P03-M10 | Approved 2026-12-19 by merging pull request #32 |
| D-174 | How does the first platform owner come about? | The person registers, confirms their address and turns on two-step sign-in like anyone else. Someone with access to the server then runs `tickevents appoint-platform-owner <address>`. It uses the login of the migrations, works only while there is no platform owner, and ends that person's sessions. An account that belongs, or ever belonged, to a workspace is refused. The running application cannot appoint anyone. There is no other way in, and no emergency access (GAP-048) | P03-M10 | Approved 2026-12-19 by merging pull request #32 |
| D-175 | How does someone move to a new phone? | By adding the new app next to the old one, which keeps working until the new one gives a right code. This replaces "turn it off, then on" for everyone, because in between the password alone was enough. Staff cannot turn two-step sign-in off at all; the database refuses it too | P03-M10 | Approved 2026-12-19 by merging pull request #32 |
| D-176 | Who reads the platform's own history? | Platform owner, security administrator and auditor. The other five staff roles can sign in and reach nothing more until P04 builds what they are for | P03-M10 | Approved 2026-12-19 by merging pull request #32 |
| D-177 | When and where are the API and database first hosted? | Bring the staging copy of D-153 forward, from the end of Phase 03 to now, as the owner's audit (P006A) asks for: `postgres`, `migrate`, `api` and `web` in a new `staging` environment in Amsterdam, without a public address. `worker` waits for a domain and a Resend key. About 3 to 6 dollars of use a month, expected to fit in the plan already paid for. Steps and figures are in [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md#first-hosted-copy) | Now | Approved 2026-12-20 (owner: "all approved") and done the same day |
| D-130 | Session limits | Workspace users: 12 hours unused, 7 days at most. Platform staff: 30 minutes and 12 hours | P03 | Approved 2026-12-17 (D-027) |

## Product, commercial, legal and operational

| ID | Question | Recommendation | Owner | Needed by | Status |
|---|---|---|---|---|---|
| D-233 | **Which logo?** P002 §13 and IMG-21 specify the brown ticket with a checkmark. IMG-23 and IMG-24, sent with the same message, show an orange and pink "TE" monogram | Ticket was recommended; the owner chose the monogram | Owner | P02 | Approved 2026-12-13: "TE" monogram (D-017) |
| D-234 | Should the interface colours follow the new logo? | Keep the brown and cream palette (D-108) for the interface, and use orange and pink only in the logo. Check in P02 whether a small accent helps | Owner | P02 | Superseded by D-024 on 2026-12-14 |
| D-235 | Which artwork is "the latest supplied artwork" of P003 §3? No new file came with P003 | Treat the approved TE master (D-017, IMG-25) as the reference until the owner sends another | Owner | P02-M9 | Decided 2026-12-14 (owner): keep the approved TE logo (D-017) as the reference |
| D-236 | Which fonts may organizers choose? | A short list, each with an open licence for web and print, the letters our languages need, and served from our own site. Outfit is the default. No font uploads | Owner | P07 | Open |
| D-201 | Who holds ticket money, and what organizer checks apply? | Licensed provider with split settlement; fallback is the organizer's own account. Take legal advice now | Management, counsel | P09; start now | Open |
| D-202 | Production pricing | None until research and tax advice | Management | Paid pilot | Open |
| D-203 | Hosting region and data transfer | Amsterdam, after latency tests and legal advice | Owner, counsel | First staging; real data | Open |
| D-204 | MVP boundary | Accept [MVP_SCOPE](../01-product/MVP_SCOPE.md) | Owner | P05 | Awaiting approval |
| D-205 | Controller and processor roles | Organizer controls attendee data; SyncScore processes it | Counsel | P05 | Open |
| D-206 | GitHub plan | No longer needed for branch rules while the repository is public (D-019). Revisit if it becomes private again | Owner | P01-M7 | Closed |
| D-207 | Refund rules, fee return and approval thresholds. Also who approves when a workspace has only one person, since nobody approves their own request | None yet; needs policy. Admins approve by default (D-029) | Management | P08 policy, P09 build | Open |
| D-208 | Name, domain and social handles | Run trademark and domain checks before spending on branding | Management | Public branding | Open |
| D-209 | Who pays the platform fee by default? | Organizer's choice; default open | Management | P09 | Open |
| D-210 | Default personal data on passes | Name shown, phone masked, nationality off | Owner | P08 | Proposed |
| D-212 | Event states | Store decisions, calculate time and stock labels | Owner | P06 | Proposed |
| D-214 | Repository ownership | The repository is under a personal account. Consider moving it to a SyncScore organization | Owner | Before more contributors join | Open |
| D-215 | Retention periods | Periods in [DATA_PRIVACY](../06-security-and-compliance/DATA_PRIVACY.md) | Counsel | P08 | Open |
| D-216 | Email, SMS and WhatsApp providers | Email: Resend. Evaluate the others in P11 | Owner | P03, P11 | Email decided 2026-12-17 (D-029); others open |
| D-217 | Staff access to tenant data | Time-limited, with a reason, visible to the tenant; no signing in as a customer | Owner | P04 | Approved 2026-12-17 (D-032) |
| D-218 | Ticket hold and late payment | 15 minutes; late payment issues if stock remains, otherwise refunds | Owner | P08 | Proposed |
| D-219 | Rounding of fees | None yet; ask the accountant | Management | P09 | Open |
| D-221 | Public reference numbers | Scope or randomize, so competitors cannot read sales volume | Owner | P06 | Proposed |
| D-222 | Currencies per event | One per event in the MVP | Owner | P06 | Proposed |
| D-223 | Who approves events? | Approval inside the tenant, optional; SyncScore reviews risk separately | Owner | P06 | Proposed |
| D-224 | Merging duplicate attendees | None yet | Owner | P08 | Open |
| D-225 | Cash and at-gate sales | None yet; affects the ledger and fees | Management | P08 | Open |
| D-226 | Failed subscription payment | Never block admission at a live event | Management | P12 | Proposed |
| D-227 | Effect of suspending a tenant | Stop sales, keep existing passes working, review payouts | Management, counsel | P04 | Approved 2026-12-17 (D-032) |
| D-228 | Private event access | Unguessable link, optional code | Owner | P07 | Proposed |
| D-229 | Attendee sign-in | Personal link plus one-time code; no password to buy | Owner | P08 | Proposed; to be replaced by D-240 (P006) |
| D-230 | What supervisors can override | Hours, gate and already used only | Owner | P10 | Proposed |
| D-231 | Default roles and second approver for solo owners | Matrix in [ROLES_AND_PERMISSIONS](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md) | Owner | P03 | Roles approved 2026-12-17 (D-028); approvers settled (D-029), except for a workspace with one person (D-207) |
| D-232 | Recovery targets | Values in [BACKUP_AND_RECOVERY](../09-infrastructure/BACKUP_AND_RECOVERY.md) | Owner | First pilot | Proposed |
| D-237 | File storage provider and cost | Compare Railway's object storage with another S3-compatible provider on price, region (D-203) and private access; nothing is set up before approval (DEP-014) | Owner | P05-M4 | Open |
| D-238 | SMS provider for one-time codes | Moves forward from P11 (D-216) because attendees sign in with codes. Compare providers that reach the opened markets, with country limits and spending caps. Development uses a local folder | Owner | Before attendee sign-in is hosted (P06) | Open |
| D-239 | Attendee access by event state | The table in [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md#event-states-and-access-d-239-p006-40): only Completed revokes at once; Cancelled keeps access until refunds and support are settled; Postponed, Rescheduled and Suspended keep it | Owner, counsel | P06 | Proposed |
| D-240 | Attendee sign-in, replacing D-229 | For active events: the mobile number and a code, per event (P006). After an event: the order's personal link plus a code to the number on the order, for a limited period. No list of tickets across organizers. "Access my ticket" starts from that link or from the event | Owner | P06, P08 | Proposed |
| D-241 | Organizer's mobile number | Optional at registration. Required only when a market or verification rule asks for it, and then confirmed by a code once an SMS provider exists | Owner | P05-M2 | Proposed |
| D-242 | Retention of attendee data | The periods and holds in [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md#what-is-deleted-and-when-d-242-p006-36-to-39). Part of D-215 | Counsel | Before real attendee data | Open |
| D-243 | What a workspace may do before activation | Everything that does not reach the public or money: settings, team, drafts of events. Publishing free events needs a confirmed owner, an open market and accepted terms. Paid events also need the verification their rules require and a connected payment provider (P09) | Owner | P05-M6, P06 | Proposed |

## Conflicts found in source material

| Topic | Sources | Handling |
|---|---|---|
| Colours | P001 §8; IMG-15; IMG-16 all differ; P003 §5 revises them | P003 (D-024), values approved (D-125, D-025). Before that, P001, confirmed by P002 (D-108) |
| Logo | Ticket with checkmark (P001, P002, IMG-21); "TE" monogram (IMG-23, IMG-24) | "TE" monogram (D-017) |
| Folder names | `frontend/` in P002 §4; `apps/web` approved in D-104 | Kept `apps/web`; P002 allows existing conventions |
| First migration | "Create tenants table" as an example in IMG-21; P002 §7 requires approval for business tables | No tenants table until P03 |
| Health address | `/api/health` with version in IMG-21; three endpoints without internal details in P002 §9 | P002 §9 |
| Supporting libraries | Called candidates in P002 §6 and proposed in IMG-22; approved in D-015 | Approved, as recorded in D-015 |
| Primary font | P001 and IMG-19: Outfit; IMG-15: Poppins | Outfit (D-005) |
| Line under the logo | Three different lines | P001 slogan (D-003) |
| Roadmap | 7 phases (IMG-12); 15 steps (IMG-20); 16 phases (P001) | P001 (D-011) |
| Creation steps | Eight and five, both in IMG-06 | Mapped to Advanced and Quick |
| Product name | EventAxis and Tick'Events | Tick'Events (D-002) |
| Default roles | Matrix approved in D-028; nine templates in P004 §21 | Names of P004, approved matrix, ten roles (D-139) |
| Password length | 12 in our documents; 15 in P004 §12 | 15 (D-136) |
| Platform staff | Five roles in our documents, in P04; seven in P004 §26, in P03; eight in P005 §13 | P004 (D-140, D-141); the eighth in D-146 |
| Console menu | Five groups in P003 §14; seven in P005 §4 | P005 (D-152) |
| Railway services | P005 §47 asks to keep the existing backend service and PostgreSQL; the project has only the web service | Recorded; adding them needs approval (D-153) |
| Phone number on the pass | Full in IMG-15; masked in IMG-07, IMG-18 and P001 | Masked by default (D-210) |
| Attendee sign-in | Link and email code (D-229, ATTENDEE_PORTAL); mobile number and code per event, no email (P006 §24) | P006, as D-240 proposes |
| Attendee's tickets | One list across organizers (ATTENDEE_PORTAL); nothing across events (P006 §31, §32, §47) | P006: each event apart (D-240) |
| Phone number as a key | "A phone number alone should not unlock past tickets" (ATTENDEE_PORTAL); a number with a code opens an active event (P006 §25) | Both: active events by number, past orders by their link (P006 §41, D-240) |
| SMS | Chosen in P11 (D-216); needed for codes in P05 and P06 (P006 §27) | Provider chosen earlier (D-238) |
| Attendee access and cleanup | In P05 with fixtures (P006 §53); no fabricated event relationships (P006 §48) | Recommended in P06 (D-158) |
| Organizer types | Configured in the console (P006 §8); not in the approved P04 plan | Added to P04-M6 (D-164) |
| Wordmark in the concept images | Orange italic text "Tick'Events" (IMG-30, IMG-31); approved "TE" logo (D-017) | D-017, through the `Logo` component |
| Default country | "+254" and "KE" preselected in IMG-30; no Kenyan default (P001, CLAUDE.md) | The event's market first, no fixed default |
| Railway services | P006 §59 asks to keep backend and database services; the project has only the web service | Recorded; adding them needs approval (D-153) |

## Adding a decision

Record the question, options considered, recommendation, owner, date and source of approval. Significant architecture decisions also get an [ADR](../adr/README.md) when approved.
