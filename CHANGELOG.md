# Changelog

Notable changes to Tick'Events, newest first. The format follows Keep a Changelog. Versioning rules are in [RELEASE_MANAGEMENT.md](docs/09-infrastructure/RELEASE_MANAGEMENT.md).

## Unreleased

### Added

- Phase 00 documentation baseline: product, business, brand, architecture, modules, security, development, quality, infrastructure and governance.
- Standing development guide (`CLAUDE.md`) and repository hygiene files.
- Two supplied brand boards, stored as reference material.

- Phase 01 foundation: Rust API with health and status endpoints, PostgreSQL roles and migrations, React skeleton, exact money type, automated tests, CI workflow and container file.
- Foundation screen with the approved "TE" logo, Outfit, light, dark and system themes, and live connection checks for developers.
- Public status endpoint, and configurable request and database limits.
- Web server and container files for later hosting.

- Phase 02 design system: the TE palette and icon set, tokens, light and dark themes, 54 documented components, translation with React Intl, and layouts for the public site, organizer workspace, attendee portal, scanner and owner console. The layouts are visible only in developer builds.
- Event Design Studio patterns, the Phase 02 completion report and a Phase 03 plan.
- Workspaces, people and memberships in the database, kept apart by forced row-level security, with tests that fail if any table lacks it.
- An audit trail the application cannot alter, and limits on repeated attempts.
- A background worker that sends email, through Resend or into a local folder.
- Accounts in the API: registration, email confirmation, sign-in, recovery, and sessions that a person can see and end. No screens yet.
- Workspaces in the API: creating, opening and renaming one, ten default roles, roles an organizer defines, and rights for one member, with an optional end.
- Two-step sign-in with an authenticator app and recovery codes, confirming identity before sensitive changes, and changing the password. In the API only.
- A person's names and preferences, changing the email address, staying signed in, known devices, signing out everywhere and recent account activity. Emails now also have an HTML part. In the API only.
- Inviting people to a workspace by email, a register of its people, and suspending, restoring, removing and leaving. In the API only.
- Handing a workspace over to another member, archiving, reopening and closing it, its history, required two-step sign-in, and signing a member out of it. In the API only.
- Staff accounts for running Tick'Events itself, kept apart from every workspace, a command that appoints the first platform owner, and a history of the platform. In the API only.
- Moving to a new authenticator app without turning two-step sign-in off.
- Screens for the security of an account: password, email address, two-step sign-in, browsers and sessions, and recent activity. Not in the live site yet.
- Screens for workspaces: creating and changing between them, inviting people, joining, and managing who belongs. Not in the live site yet.
- Screens for roles, for what each member may do and until when, and for handing a workspace over to another member. Not in the live site yet.
- Screens for a workspace's security, its history, and renaming, archiving, reopening and closing it. Not in the live site yet.
- The tenant isolation review pack, the Phase 03 completion report and its screenshots, and a script that retakes them.
- Proposed plans for Phase 07 (Design Studio) and Phase 08 (registration and tickets), from Development Prompts 008 and 009, with their decisions, gaps and risks. Nothing of them is built yet.
- The platform console for SyncScore staff: its frame, a home page and the platform's audit log, each shown only to the roles that may use it. Not in the live site yet. With it, the console's threat model, three architecture decisions and the approved map of staff permissions.
- Approvals by a second person in the console, and platform settings with their history. A change that tightens a rule applies at once; one that loosens it waits for approval, and an owner who is alone waits 24 hours and is recorded as approving alone. Every platform owner is emailed about each request. Not in the live site yet.
- The staff register in the console: everyone who runs Tick'Events, with their roles, and the history of each person's access.
- Staff invitations: a platform owner or super administrator invites someone by email with chosen roles and a reason. The owner, super administrator and security administrator roles are sent only after a second person approves. The invited person accepts from the link with an account of their own that has two-step sign-in; their other sessions end. Invitations can be sent again or withdrawn, and the database makes an account staff only through an accepted invitation (D-191 to D-195).
- Changing staff access: a platform owner or super administrator changes another staff member's roles, suspends or restores them, or signs them out everywhere, each with a reason. Giving or taking the owner, super administrator or security administrator role, and restoring someone who holds one, wait for a second person. Suspending is immediate and ends every session. Nobody changes their own access, and the database always keeps an active platform owner (D-193, D-194, D-196).
- Tenant register and Organizer 360 in the console: every workspace with its state, first owner, members and activity, searchable, filtered by state, sorted and paged, with owner addresses masked. Organizer 360 shows the workspace, who belongs and what staff did to it. Seeing an owner's full address needs the right and a reason, which the database records in the same step; at most 100 a day per staff member (D-198).
- Suspending a workspace from Organizer 360, for security at once or for administrative reasons once someone else approves, and lifting the suspension, each with a reason. Members lose access at their next request, the owners are told by email, and the workspace's own history says that Tick'Events did it, without the staff member's name or reason. Restriction is not offered until its limits are decided (D-199, D-290).
- Setting up a workspace from the console for an organizer: a draft with nobody in it, whose owner is invited by email and takes it with their own confirmed account and two-step sign-in. A retry makes no second workspace, and a failure leaves nothing behind. Staff can invite the owner again, to a corrected address, while nobody has accepted.
- A register of everyone on Tick'Events in the console, masked, searchable by name or by a whole address, with each account's own state kept apart from its workspace memberships. Staff may show a full address for a recorded reason, and restrict an account, restore it or sign it out everywhere, each with a reason. A restricted account is signed out at once and cannot sign in; its memberships and tickets do not change; the person is told by email and in their activity. Staff accounts are changed only under Staff.
- Passkeys: a person adds passkeys under Security, names, renames and removes them, and signs in with one without typing an address. The device checks its owner, so a passkey counts as both steps; it can also confirm identity. A passkey from another site, or one the account never registered, is refused, attempts are limited, and each addition or removal is emailed to the owner (D-289, D-197).
- The whole application runs in production on Railway, for testing, at an address Railway made.
- Countries and markets, currencies and languages in the platform console: registers that start empty, markets that open only step by step with a second person's approval, and a launch checklist. Nothing reads them yet.
- An integration registry in the platform console: providers for each environment, with credentials sealed as soon as they are typed, never shown again, put in use only after a second person approves, and revoked at once. Nothing is connected to any provider yet.
- Plans in the platform console: versions with prices per currency in its own decimal places, fees on tickets, trials, markets and what each plan includes. A published version never changes, publishing waits for a second person, and nothing is charged yet.
- Subscriptions in the platform console: which plan each workspace is on and from when, trials that can be extended or ended, changes of plan that can wait for a later day, and cancellation, with every subscription kept. One entitlement service answers what a workspace's plan includes, for the console now and for every module later. Nothing is charged, renewed or limited by a payment status.
- Feature flags in the platform console: a switch for each feature, off when made, with a setting for everyone, a stop for emergencies, and rules for one workspace, a plan or a country that decide in a fixed order, each change with a reason and kept in its history. One flag service that every module will ask; a flag can only switch a feature off, never grant access. No part of Tick'Events reads a flag yet.
- One calculator for plan terms: what a subscription and the fee on a ticket come to in any currency, with discounts applied in a fixed order and never below zero, and a rounding rule that staff must choose while the rule for fees is undecided. Staff can work out a quote on a plan version; nothing is charged or kept.
- A register of discounts in the platform console: a percentage or fixed amount off the subscription or the fee on each ticket, for a plan, a country or one workspace, between set dates. Every discount waits for a second person, its terms never change once asked, ending one only brings its end forward, and approved discounts in force can be included in quotes. Nothing is charged.
- Legal documents in the platform console: terms, notices and agreements with versions, a recorded review of each draft, and publishing by a second person from a chosen date. A published version never changes. Acceptance comes next.
- Accepting legal documents: anyone reads the published versions, the form that creates an account asks to accept those in force, and a signed-in person is asked to accept a new version once it applies. Each acceptance is kept as evidence that never changes, and staff see it in the console.
- Organizer types and verification requirements in the platform console: staff list what organizers may be, what each is asked to provide by type, country, plan and whether they sell tickets, and see what applies. A requirement never changes once added; it is retired and replaced. The review queue comes next.
- Verification cases and their queue in the platform console: staff open one case per workspace, which keeps the requirements that applied, then record what was received, assign a reviewer, review, ask for more information, and verify (with an optional expiry) or reject, each with a reason and the evidence in words. Verifying and rejecting need the right to approve. The workspace's own history shows each step, done by Tick'Events. Platform verification is not regulatory approval.
- Support cases: a signed-in person opens a case from their account, optionally about one of their workspaces, follows the replies and answers or closes it; staff work the queue in the platform console with replies signed "Tick'Events support", internal notes the person never sees, assignment, priority, resolution and closing. Emails name the case but never the words. Only the person who opened a case and support staff can read it.

### Changed

- Passwords may be 8 characters, and every account turns on two-step sign-in before it creates, joins or opens a workspace. Common short passwords are refused as well as long ones. Existing passwords keep working. A workspace no longer chooses whether to require two-step sign-in, since all of them do.

### Fixed

- Layouts hold with text at twice the size, and controls keep their meaning in high-contrast mode.
- `npm run db:start` no longer hangs when its output is piped on Windows.
- People and invitations list roles in the order they were given.
- The list of browsers on the security page uses the full width, as the cards above it do.
- The console no longer says a currency or language was added or changed when the change was refused.

No product features exist yet.
