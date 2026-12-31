# Session handover

Newest session first. Replace details that are out of date; keep a short history.

## Session 004: 2026-12-13, Phase 02

**Goal:** finish Phase 01, then build Phase 02 milestones under the standing push policy (D-020).

**Done**

- Phase 01 approved (D-018). `main` requires a pull request and the five CI checks (D-022).
- P02-M1 merged (#3): Tailwind over tokens, React Aria, the gallery, colour and size checks; D-121 allows React Aria's two fixed stylesheets.
- P02-M2 merged (#4): complete tokens.
- P02-M3 on `feat/p02-m3-actions`: `Button`, `IconButton`, `TextLink`, `ExternalTextLink`, `ButtonLink`, `ActionMenu`, danger tokens, Lucide icons (D-122, approved by D-023).

**Not done, and why**

- The CI log step printed "No such container: web" when a job failed early. Fixed in pull request #6.
- The first CI run of P02-M3 failed in Firefox: a leftover button rule gave icon buttons side padding, so they overflowed. Chromium did not report it; a size check now does.
- The merged branch `feat/p02-design-system` is still on GitHub; deleting it needs approval.
- No screen reader, phone or real Safari check; browser tests stand in for them.

**What the next session must know**

1. Claude may push branches and open pull requests; only the owner merges (D-020).
2. Import icons only from `shared/ui/icons.ts`. Menus and dialogs use React Aria and must stay out of the home page's first load.
3. First-load JavaScript is 123.0 KB of 150 KB after P02-M11.
4. Safari does not focus a clicked button. Browser tests that check focus return open dialogs by keyboard.
5. Interface text goes in `apps/web/src/shared/i18n/`; lint refuses it in components. Developer-page text goes in `en.developer.json`.
6. Merging to `main` deploys on Railway (R-020). Never generate a Railway domain or change the service without approval (D-126).

- P02-M3 merged (#5) and the CI log fix merged (#6). Four merged branches deleted from GitHub.
- P02-M4 merged (#7; D-123 and D-124 approved). The market-value check merged (#8; GAP-025 closed).
- P02-M5 merged (#9): dialogs, side panel, toasts, inline alert, progress, skeleton, empty state.
- P02-M6 merged (#10): register, status badges, filters, pagination.
- P02-M7 merged (#11). Its first CI run failed in WebKit: the button hover faded to 90% opacity, which took dark-mode contrast to 4.49:1. Hover now uses its own tokens, covered by the contrast test.
- P02-M8 on `feat/p02-m8-translation`: React Intl; text in `shared/i18n/en.json` and `en.developer.json`; `t()` and `td()`; lint against literal text; pseudo-language `?locale=en-XA`; `check:developer-text` (GAP-024 closed). First-load JavaScript is 122.4 KB.

- Development Prompt 003 received (D-024) and recorded: [prompt register](PROMPT_REGISTER.md), Phase 02 amendment with milestones P02-M9 to M13, D-125, D-126, D-235, GAP-029, GAP-030, R-020. On branch `docs/p003-roadmap`.
- P02-M9 on `feat/p02-m9-brand-colours`: interface colours moved to the TE palette (values approved 2026-12-15, D-025; every contrast pair passes, including header text and filled buttons against the page); brand colours and gradient as tokens, used only for the band under the site header; icon set from the master (16, 32, 48, ICO, 180, 192, 512, maskable, social image); the colour check now ignores token references such as `var(--brand-pink)`. Chromium browser tests: 115 passed.
- P02-M10 on `feat/p02-m10-shells` (stacked on P02-M9): attendee portal and scanner shells; workspace and console menus regrouped to P003 §13 and §14 with stable ids (M01 to M20, `X05.*`, `X02.*`) and permission metadata; desktop sidebar collapses to the rail and is remembered; `PageHeader` with breadcrumbs; header placements in previews only; `AdmissionResult` with admit and deny tokens and a no-connection state that never admits. D-127 proposed (attendee menu). Hero, feature and event cards moved to P02-M11. Chromium: 143 passed.
- Railway inspected: one web service deploying `main` with the development server, no address, us-west2, no CI wait. With the owner's approval (D-126) it now builds `apps/web/Dockerfile` in Amsterdam with `API_UPSTREAM` set. The owner turned on "Wait for CI" (GAP-030 closed); that reset the region once, and it was set back to Amsterdam.

- P02-M8 merged (#12). D-235: the approved TE logo stays the reference.

- P02-M9 (#15) and P02-M10 (#16) merged and deployed on Railway. #15 and #16 conflicted because they were stacked and `main` takes squash merges. Build each milestone from `main`, one pull request at a time.
- P02-M11 on `feat/p02-m11-components`: `EditForm`, `FormSteps`, register `selection` and `error`, `MetricCard`, `ChartContainer`, `BarChart`, `Tabs`, `DescriptionList`, `Hero`, `FeatureGrid`, `EventCard`, footer groups; `color.chart`; the proposed homepage at `/preview/public`. What P003 §17 lists and is not built is in [DESIGN_SYSTEM](../03-brand-and-design/DESIGN_SYSTEM.md#coverage-of-p003-17), with when it is due. Nothing on the live site changed.

- P02-M11 merged (#17). CI found that Safari left a focused field behind the sticky save bar; `EditForm` scrolls it clear. Run new browser tests with `CI=1` before pushing, so that WebKit is tried first.
- P02-M12 on `docs/p02-m12-design-studio`: [EVENT_DESIGN_STUDIO](../03-brand-and-design/EVENT_DESIGN_STUDIO.md), D-128 and D-236 proposed, and every shared component documented. `check:docs` now fails for an undocumented one.

- P02-M12 merged (#18). D-127 and D-128 approved (D-026). Its first CI run on `main` failed because Docker Hub refused a download; the failed jobs were rerun, and the browser job then stalled on a download. Both reached Railway with #19, whose run on `main` passed.
- P02-M13 on `docs/p02-m13-completion`: `reach.spec.ts` (remaining widths, doubled text, keyboard walk, high contrast) found and fixed real faults; [completion report](../07-development/PHASE_02_REPORT.md), screenshots and [Phase 03 plan](../07-development/PHASE_03_PLAN.md). D-129 and D-130 proposed; GAP-031 and GAP-032 opened.

- P02-M13 merged (#19). Phase 02 and the Phase 03 plan approved (D-027).
- P03-M1 on `feat/p03-m1-tenancy`: migration 0002, `tenancy` crate (`UserTx`, `TenantTx`), TEN tests, ADRs 0005 to 0007. Nothing calls the crate yet; sign-in and endpoints follow. `users` has read rights only until P03-M4.

- P03-M1 merged (#20). Default roles approved (D-028).
- P03-M2 on `feat/p03-m2-audit-limits`: migration 0003, `audit` and `limits` crates. Still to do with sign-in (P03-M4): a setting for the limiter's key, client address behind the proxy, figures per endpoint, and the 429 answer with `Retry-After`. Clearing expired `rate_limits` rows comes with the worker (P03-M3).

- P03-M2 merged (#21). Approvals, assignment to people and Resend decided (D-029).
- P03-M3 on `feat/p03-m3-worker-email`: migration 0004, `jobs` and `email` crates, `worker` and `email-check` commands, first notice (`account.email`). Checked by hand: a killed and restarted worker, and Resend refusing a false key. Nothing adds a job yet. For P03-M4: make a link's token inside the job, never in its payload, and let an earlier token keep working until it expires, because a retry may make a second one after the first was sent.

- P03-M3 merged (#22), which approves D-131.
- P03-M4 on `feat/p03-m4-accounts-sessions`: migration 0005, `accounts` crate, eleven account endpoints, `WEB_ORIGIN`, `LIMITS_KEY` and `CLIENT_ADDRESS`. Walked through by hand with the API, worker and web server running. Disabling four protections one at a time showed that the tests notice each; the one for parallel use of a link did not at first and was made stricter. GAP-036 to GAP-039 opened.
- For P03-M5: `http/caller.rs` has `Person` (signed in) and `Anyone`; S-2 needs each route to declare a permission or say it is public. For P03-M6: `sign_in` starts the session itself, so a second step goes between the password check and `start_session`; recovery must not touch the factors. For P03-M7: emails link to `/confirm-email#…` and `/reset-password#…`; browser tests run on port 4173 and need `WEB_ORIGIN` set to it; the sign-in error must mention an unconfirmed address, because the API does not tell them apart.

- P03-M4 merged (#23), which approves D-133 to D-135.
- Development Prompt 004 received and recorded on `docs/p004-phase-03` (D-030): full text in [prompts/P004.md](prompts/P004.md), section map in the [prompt register](PROMPT_REGISTER.md#p004-section-map), new order of work in the [amendment](../07-development/PHASE_03_PLAN.md#amendment-development-prompt-004). D-136 to D-145 proposed, GAP-040 opened. No code changed.

- P004 record merged (#24); D-136 to D-145 approved (D-031).
- Development Prompt 005 received and recorded on `docs/p005-phase-04`: text in [prompts/P005.md](prompts/P005.md), [section map](PROMPT_REGISTER.md#p005-section-map), proposed [Phase 04 plan](../07-development/PHASE_04_PLAN.md), D-146 to D-154, GAP-041 and GAP-042. The owner will keep sending a prompt for each phase; record each the same way, and do not start its phase before the one before it is approved. No code changed.

- P005 record merged (#25). Phase 04 plan and its decisions approved; the owner approves alone (D-032).
- P03-M5 on `feat/p03-m5-roles-workspaces`: migration 0006, `workspaces` crate, nine endpoints. Ten protections were removed one at a time. The tests noticed nine; the tenth, an administrator adding a right to another one without touching their role, got its own case. D-155 proposed.
- For every later feature: open a workspace only through `Workspaces::open`; add its permissions to `Permission` and to `is_permission` in a new migration; list its endpoints in `ENDPOINTS` of `workspaces.rs`. For P03-M6: ask to confirm identity on `PUT …/access` and the role endpoints. For P03-M9: members, invitations, ownership transfer, `tenant.audit.read`, archiving and closing; names of fellow members need their own policy on `users`.

- P03-M5 merged (#26).
- P03-M6 part 1 on `feat/p03-m6-second-step`: migration 0007, `second_step.rs`, `code.rs` and `sealed.rs` in the `accounts` crate, seven endpoints, `ENCRYPTION_KEYS` (the API does not start without it; copy the line from `.env.example` to `.env`). Sixteen protections were removed one at a time. The tests noticed fifteen; the sixteenth, a lock, turned out to exist twice, and removing both is noticed. D-156 and D-157 proposed.
- For P03-M6 part 2: `renew_session` and `delete_other_sessions` exist; a person's identity is checked by `prove`, and `must_be_confirmed` guards a change. For P03-M7: the client draws the QR code (`otpauth://totp/…`), shows recovery codes once, and on `NOT_CONFIRMED` asks for the password, calls `POST /sessions/current/confirm` and repeats the request. For P03-M10: `SecondStep::enabled` says who has it.

- P03-M6 part 1 merged (#27), which approves D-156 and D-157.
- Development Prompt 006 received on 2026-12-18 and recorded on `docs/p006-phase-05`: text in [prompts/P006.md](prompts/P006.md), [section map](PROMPT_REGISTER.md#p006-section-map), proposed [Phase 05 plan](../07-development/PHASE_05_PLAN.md), new [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md), D-158 to D-166, D-237 to D-243, GAP-044 to GAP-046, R-021 to R-024, DEP-015, IMG-27 to IMG-31, and an attendee rule in CLAUDE.md. Attendees now prove a mobile number per event and keep no account; D-229 is to be replaced by D-240. Merged (#28). No code changed. Phase 05 starts only after Phases 03 and 04 are approved.
- P03-M6 part 2 on `feat/p03-m6-profile-devices`: migration 0008, `profile.rs`, `address.rs`, `known_device.rs` and `activity.rs` in the `accounts` crate, eight endpoints, `server/src/letter.rs` for emails with an HTML part. The registered name is now `firstName` and `lastName`. Fifteen protections were removed one at a time and fourteen were noticed. The fifteenth, the person's id in the delete of a device, is also enforced by row-level security, which the cross-person test meets. Walked through by hand with the API and worker. GAP-039 closed, GAP-043 opened.
- For P03-M7: the cookies are `tickevents-session` and `tickevents-device` (`__Host-` outside development); send `staySignedIn` with a sign-in; `/account/activity?before=` pages by the last item's id.

- P03-M6 part 2 merged (#29).
- P03-M9 part 1 on `feat/p03-m9-people`: migration 0009, `invitation.rs`, `member.rs` and `notice.rs` in the `workspaces` crate, `InvitedTx` in `tenancy`, eleven endpoints in `http/people.rs`, `workspace_notices.rs` for the emails. Twenty-five protections were removed one at a time, and the tests noticed each. Walked through by hand with the API and worker. D-167 and D-168 proposed, GAP-047 opened.
- For part 2: add `tenant.audit.read`, `tenant.security.read` and `.update` to `Permission` and `is_permission`; lock the `tenants` row before anything that changes who owns a workspace, as `leave` does; moving a state needs a grant on `tenants.status`, which the application does not have yet. The two-step status in the register must not show `user_factors` to a workspace. For P03-M11: the invitation page is `/invitation#…`; it opens the link without signing in, and the person may have to register and confirm before they accept.

- P03-M9 part 1 merged (#30), which approves D-167 and D-168.
- P03-M9 part 2 on `feat/p03-m9-ownership`: migration 0010, `ownership.rs` and `security.rs` in the `workspaces` crate, `begin_even_archived` in `tenancy`, eleven endpoints in `http/governance.rs`, five new emails. Twenty-four protections were removed one at a time and the tests noticed twenty-three. The lock against two owners leaving at once was noticed only by luck, so a test now forces that overlap. Walked through by hand with the API and worker. D-169 to D-172 proposed.
- `Workspaces::enter` holds the checks every member passes: signed out, and two-step sign-in. Anything that opens a workspace another way must go through it. For P03-M10: `users.has_second_step` says who has two-step sign-in without opening `user_factors`; staff need their own login to move a workspace between states, because the trigger refuses `tickevents_app`. For P03-M11: on `SECOND_STEP_REQUIRED` lead to the account's security page; translate the actions of the history, which are fixed names such as `member.suspended`.

- P03-M9 part 2 merged (#31), which approves D-169 to D-172.
- P03-M10 on `feat/p03-m10-platform-boundary`: migration 0011, `staff` crate, `StaffTx` in `tenancy`, two endpoints in `http/staff.rs`, the command `appoint-platform-owner`, and replacing an authenticator app. Twenty-three protections were removed one at a time, and the tests noticed each. Walked through by hand with the API, worker and command. D-173 to D-176 proposed, GAP-048 opened. The first CI run failed: `member_name` took whole rows, and the PostgreSQL in CI is newer than the 17.5 on this computer. It now takes plain values, and a test forbids the pattern.
- For P03-M7: `POST /account/second-step` now also starts replacing an app, so `SECOND_STEP_ON` no longer exists; hide "turn off" from staff, or explain 409 `STAFF_ACCOUNT`. For P04: the application's login cannot write `staff_roles` or `platform_events`, on purpose. P04-M1 decides which login the console uses; do not simply grant it to `tickevents_app`.

- P03-M10 merged (#32), which approves D-173 to D-176.
- P03-M7 part 1 on `feat/p03-m7-account-screens`: `features/account` with the pages of the [plan](../07-development/PHASE_03_PLAN.md), `apiSend` in the API client, `PasswordField`, text in `en.account.json` through `ta()`, build setting `WEB_ACCOUNTS`. Browser tests have a database of their own (`tickevents_browser_tests`, made anew for each run) and start the worker, so they read real emails from `.local/browser-tests-mail` (`mailbox.ts`). In CI each browser is a job of its own, and the required check `browser` passes only if all three did.
- Found on the way: the form library passes the event as a second argument, so `Form` now hands over the values only; focus did not move when a link led from one frame to another, so `useFocusMainOnNavigate` remembers the page outside the frames; the phone menu icon had the wrong colour.
- In Firefox under Playwright, a mouse press just after a page change was lost once in CI and once in about 490 tries here: `mouseup` arrived, `mousedown` did not, even for a listener on the document. So it is not our code, but the reason is not proven. That step of the journey now submits with Enter. Look here first if a click in a Firefox test seems to do nothing.
- For part 2: add pages under `account` in `routes.tsx` and links in `account-area.tsx`. `apiSend` returns nothing and takes no `{id}` yet; two-step sign-in needs both. Keep data of a person under a query key that starts with `account` only if it may outlive the session: everything else is dropped when the session ends. `/confirm-new-email#…` can use `useLinkToken`. For P03-M11: `/invitation#…` too; sign-in returns to the page given as `from` in the router's state.

- P03-M7 part 1 merged (#33).
- P006A on `fix/full-stack-audit`: Railway and CI inspected. Only the web app is hosted ([audit](../09-infrastructure/RAILWAY_DEPLOYMENT.md#audit-of-2026-12-20)); hosting the rest is proposed in D-177. The run of #32 on `main` had failed on BUG-002 and nobody noticed: after each merge, look at the run on `main`. Ids now keep their order within a millisecond; `TimeOrderedIds` is made with `new`, and a process shares one. The `container` job runs with production settings. Nothing on Railway was changed.
- If this computer sleeps during a test run, requests time out and tests fail with 503. Run them again.

- P006A merged (#34). With the owner's approval the web service went back to Amsterdam and `staging` was made: what was checked, and the traps, are in [RAILWAY_DEPLOYMENT](../09-infrastructure/RAILWAY_DEPLOYMENT.md#first-hosted-copy). Secrets exist only as variables in Railway. The only record in staging is the generated account `chain@example.test`. `railway restart` waits for ever on a database; restart from the dashboard or Railway's tools.

- P03-M7 part 2 on `feat/p03-m7-security-page`: `features/account/security`. `useIdentityCheck` gives `confirmed(request)`, which asks for the password when the API answers `NOT_CONFIRMED` and then repeats the request; use it for every such change in P03-M11. `apiSend` takes `[path, id]` for an address with `{id}`, `apiAsk` returns a checked answer, and `apiGet` takes a query. Unit tests share `testing.tsx`, browser tests `people.ts`, `authenticator.ts` and `database.ts`, whose `letConfirmationLapse` makes the API itself answer `NOT_CONFIRMED`. Read the result lines of a browser run as well as its exit code: a background run once reported 0 with two failures. Keep each browser test short; WebKit takes up to 3 seconds per click on this computer.
- In browser tests an action now waits at most 15 seconds, so a missing control fails its own step. A link that differs from the page's address only after `#` does not reload the page: go elsewhere first.

- P03-M7 part 2 merged (#36). P03-M11 part 1 on `feat/p03-m11-workspace-screens`: `features/workspace`, text in `en.workspace.json` through `tw()`. `SignedIn` is the gate for anything that needs an account, and `useAccount` reads what it found. Inside a workspace, `useWorkspace` gives the workspace and `may(permission)`, `useQuestion` asks, confirms identity, makes the change and says so, and `Refusal` explains a refusal. Keep data under `placeKey`, or it can outlive the workspace. API addresses with several ids: `[path, id, id]`. For part 2: add pages to the menu in `workspace-area.tsx`; the roles and their permissions are read already (`rolesQuery`).
- When one frame takes the place of another at the same address, focus moves to the new one (`useFocusMainOnNavigate`). A browser test found that it was lost.

- P03-M11 part 1 merged (#37). Development Prompt 007 received and recorded on `docs/p007-record`: full text, section map, proposed [Phase 06 plan](../07-development/PHASE_06_PLAN.md), D-178 to D-187 and D-244 to D-255, GAP-052, R-025 to R-027, FR-EVT-014 to FR-EVT-030. Its "Proceed with Phase 06" is read with the roadmap: Phase 06 starts after Phase 05. No code changed.
- #39 merged: `expectAccessible` now waits for fades itself, through `settle` in `checks.ts`. WebKit had audited a dialog halfway through its fade-in on #38. #38 merged after one re-run: installing WebKit on the CI machine once took 26 of the job's 30 minutes.
- P03-M11 part 2 on `feat/p03-m11-workspace-part-2`: pages for roles (`roles-page.tsx`, `role-page.tsx`), a member (`member-page.tsx`, at `people/:membershipId`) and ownership (`ownership.tsx`). The rules of D-168 for the screens are in `rules.ts` (`mayActOn`, `mayGive`); the API still decides. Member access now returns `name` and `status`. New fields: grouped `CheckboxGroupField` and `TimedChoicesField` with `timedChoices`, and an end is in the person's own zone (`useOwnTimeZone`). `Unread` shows a refusal as a refusal, not as an unreachable service. For part 3: the history needs `tenant.audit.read`, and its actions and changes need text (the list is in the API's `audit` module).
- Nobody has looked at the new pages by eye yet; the browser tests check fit, touch targets and accessibility.

- P03-M11 part 3 on `feat/p03-m11-workspace-part-3`, built on part 2: `security-page.tsx`, `history-page.tsx` with `history.ts` (a record in words; `SHOWN_FIELDS` and `UNSHOWN_FIELDS` must cover every field the backend records, and a test reads the Rust to check), `settings-page.tsx`. The menu gains Security, History and Settings. `knownText` takes values. Browser tests make a draft active through `activateWorkspace` in `database.ts`, standing in for staff checks (P05); the application itself cannot.
- Nobody has looked at the part 2 and part 3 pages by eye yet.

- #40 and #41 merged; P03-M11 is complete. Part 3 had to be resolved against the squash merge of part 2: `main` equalled part 2's branch exactly, so part 3's files were kept.
- P03-M8 on `test/p03-m8-isolation` (#42): the owner reviews tenant isolation (D-033) from [TENANT_ISOLATION_REVIEW](../08-quality-assurance/TENANT_ISOLATION_REVIEW.md). F-1: sign-out and ownership offers lacked a test from another workspace; `ten_2_records_of_another_workspace_do_not_exist_here` now takes every endpoint that names a record from `ENDPOINTS`. The owner allowed screenshots by browser script for the report (2026-12-23).
- On this computer, browser runs time out when memory is short (1.7 GB free once). Close other programs before a long run; CI is the evidence.
- #42 passed all eight checks. The [Phase 03 report](../07-development/PHASE_03_REPORT.md) is on `docs/p03-m8-report`, built on #42. Its screenshots come from `tests/e2e/evidence/phase-03.spec.ts`, run on demand with `playwright.evidence.config.ts` and never in CI; it never takes the authenticator key, QR code or recovery codes, and runs in UTC so that no picture shows where it was taken. Looking at the pictures found the list of browsers narrower than the cards above it: `.register-cards` now stretches inside a `.stack`.
- Full regression on 2026-12-24: 182 backend tests and 236 unit tests pass. A unit run straight after a long browser run timed out in 3 sign-in and security tests (10 to 14 seconds); they passed alone and in two more full runs. If it recurs on a quiet computer, look at those waits.
- A Playwright `filter({ has })` locator is searched inside the outer one: start it from `page`, never from `main(page)`, or it matches nothing.

- The owner approved the isolation review and merged #42 (D-034); P03-A8 is met. #43 was merged with `main` after the squash: `main` equalled #42's branch, so this branch's files were kept. Check for leftover conflict markers after such a merge: one stayed in a file whose only difference was a final newline.

- #43 passed all eight checks after the merge with `main`, so the report's claim about browser tests holds.
- Development Prompts 008 and 009 received on 2026-12-24 with six concept images (IMG-32 to IMG-37) and recorded on `docs/p008-p009-record`, built on #43: full texts in [prompts/P008.md](prompts/P008.md) and [prompts/P009.md](prompts/P009.md) (the Railway address left out), section maps in the [prompt register](PROMPT_REGISTER.md#p008-section-map), proposed [Phase 07](../07-development/PHASE_07_PLAN.md) and [Phase 08](../07-development/PHASE_08_PLAN.md) plans, D-256 to D-286, GAP-053 to GAP-059, R-028 to R-034, FR-DSN-003 to 013, FR-REG-004 to 006, FR-TKT-007 to 015, FR-ATT-005 and 006. Nothing of them is built: both phases wait for the earlier ones.
- Decisions with the widest effect: D-256 (a structured design editor replacing the approved choices-only model of D-128) and D-270 (attendee identity per event, which must be settled before P05-M7 builds identities). The mockups show a sample name, Kenyan defaults and unlicensed photos: never copy them into the product.

- The owner merged #43 and approved the Phase 03 report (D-035). #44 was merged with `main` the same way; a conflict marker was left in `CHANGELOG.md` and removed.

- P04-M1 built on `feat/p04-m1-console`, built on #44: the [check of Phase 03](../07-development/PHASE_04_PLAN.md#phase-03-checked-against-this-plan-p04-m1), console threats T-21 to T-32, ADRs 0008 (approvals), 0009 (one access check) and 0010 (console data paths, D-188), and the staff permission map (D-287). The owner approved both on 2026-12-24 (D-036); #44 was merged and `main` merged into #45 with our side kept. The planned ADRs for public pages, admission credentials and the ledger move to 0011 to 0013.
- The console at `/console`: the menu comes from `GET /api/v1/staff/access`, and anyone without a staff role sees the same "Page not found" as for a missing address. `GET /api/v1/account` now says `staff`, true only for a staff account that holds a role, so the account menu offers the console. Permissions enter the code only when a route checks them; today that is only `platform.audit.read`.
- Tests: all backend tests pass (126 integration tests and the unit tests of each crate); console unit tests and the new `console.spec.ts` (320 and 1280px, light and dark) pass in Chromium. Firefox and WebKit run only in CI. In the full unit run, 4 tests of earlier pages timed out on first page load. One of them fails the same way on `main` on this computer, so the cause is not this change; CI decides.
- Every test person is called Amara, so platform history in a reused test database holds many records with that name. Assert on the newest one.

- P04-M2 part 1 on `feat/p04-m2-approvals`, built on #45: migration 0012 (`platform_settings`, `approval_requests`, `approval_actions`, staff records in `platform_events`), the approval engine in `staff/src/approval.rs` ([ADR 0008, as built](../adr/0008-approvals-by-a-second-person.md#as-built-p04-m2)), four settings (D-189), `platform.approvals.review` and `platform.settings.manage`, eleven staff routes, an email to every owner per request (`staff.email`), and the console pages Approvals and General settings. Staff session limits are read from the settings at each request (`accounts::session::limits`).
- The isolation guard in `tenancy.rs` now allows exactly one SECURITY DEFINER function, `staff_role_holders()`, matched by name, settings and body (D-190, approved D-037 with D-189; #45 merged the same day). Do not widen that exception; a new definer function needs its own decision.
- SQLx guesses nullability from the query plan, and CI checks against a fresh database whose plans can differ: the first CI run of #46 failed on a LEFT JOIN query that passed locally. Mark columns of the base table `"col!"` in queries with LEFT JOINs.
- `npm run db:migrate` fails while `.sqlx` lacks new queries, because it builds offline. Apply a new migration with sqlx-cli and `MIGRATION_DATABASE_URL`, then run `cargo sqlx prepare --workspace`.
- Full regression on 2026-12-25: 134 backend integration tests, 266 unit tests and 244 browser tests (Chromium) pass.
- Platform settings are shared by every test in a browser run. `resetPlatformSetting` in `tests/e2e/database.ts` puts one back at the start of a test; assert on the newest history entry.

- #46 merged (D-037 recorded D-189 and D-190). P04-M2 part 2a on `feat/p04-m2-staff`: `platform.staff.read`, `GET /api/v1/staff/members`, `/members/{id}` and `/members/{id}/history`, built on `staff_role_holders()` and `fellow_staff`, with no new database access; console pages Staff and one member, and `RecordHistory`, now shared by setting and member history. Former staff (no role left) and disabled accounts stay listed.
- Part 2b needs the owner first. D-191 asks whether the running API may write `staff_roles`, which SECURITY_ARCHITECTURE says it cannot: allowing it means a takeover of the API could make an account staff. D-192 to D-194 propose invitations, which changes need a second person, and suspension.
- On 2026-12-25 the full unit run on this computer failed 1 to 3 first-page-load tests (10 seconds) every time, on plain `main` as well; they pass alone and passed in CI for #46. Treat CI as the evidence, and look at the first lazy page load if CI ever shows it.
- Browser tests: `endAllStaffRoles` clears roles before the single-approver test, because an earlier failed test can leave another owner behind.

- D-039: the owner asked for everything in `production`, no staging, not waiting for Resend. Production now has `Postgres` 17 (Amsterdam, backups scheduled), `migrate` and `api`, with new secrets stored only in Railway, and a Railway-generated address on `web` that is kept out of the repository. Checked from outside: status `available`, 404 for the system status, security headers, 403 from another site, `noindex`. No worker, so no email: nobody can confirm an address by email until DEP-009 and DEP-003 are done.
- The production deployment needed the Railway API: `railway environment edit` cannot add a service to an environment where it has no instance, and a patch cannot create a volume; `railway volume add` can. New services and volumes start in us-west2: move them before they hold data.
- Railway skips a deployment whose commit failed CI and does not retry after a rerun; start it with a redeploy of the latest commit.

- #48 was based on #47's branch and merged into it after #47 had merged, so it never reached `main`; #49 carried the same commit to `main`. Base a stacked pull request on `main` once the one below it merges.
- The owner registered in production. With no email, their address was confirmed by an operator: `UPDATE users SET email_verified_at = now()` for that one address, run as `postgres` through `railway ssh` into the database service, printing only counts. The owner turned on two-step sign-in and was appointed platform owner on 2026-12-26 (`tickevents appoint-platform-owner`), after #50 and migration 0013 were deployed. It ran once through a one-time start command on `migrate`, which keeps the migration login there (D-119), and the start command goes back to `/usr/local/bin/tickevents migrate` afterwards.
- D-288 (approved D-040) on `feat/p04-password-two-step`: passwords from 8 characters; every workspace request, creating one and accepting an invitation need the person's own second step; migration 0013 drops `tenants.second_step_required` and `tenant.security.update`. Test people in `workspaces.rs` now have two-step sign-in (`someone`), `without_second_step` makes one without, and `confirmed` and `signed_in` send a code. In the browser tests `registerForWorkspaces` does the same.
- The breached-password list is 999,341 fingerprints (8.0 MB in the server). `scripts/breached-passwords.mjs` names the SecLists files and takes `--from=<n>` for a list counted from a longer length.
- D-289: passkeys in Phase 04 (P04-X2), with `webauthn-rs` (MPL-2.0), approved D-041 with migration 0013. Add MPL-2.0 for that crate only to `backend/deny.toml` when it is added.

- P04-M2 part 2b-1 on `feat/p04-m2-staff-invitations`, built on #51: staff invitations (D-191 to D-193 as decided, details in D-195 for the owner to confirm). Migration 0014 adds `staff_invitations`, their roles and links. The API login may write `staff_roles` and `users.is_staff` only for the person accepting a link whose invitation offered those roles; a trigger refuses any other change to `is_staff` by the API login (D-191). `UserTx::into_staff` continues the acceptance as staff in the same transaction. Approval kind `staff.invite` (not resubmittable); permission `platform.staff.manage`; six routes; console pages Invite and the invitation register on Staff; the join page `/staff-invitation#<secret>`.
- Tests: 6 new backend integration tests (`staff_invitations.rs`), the isolation guard (`tenancy.rs`) now covers the three tables, 11 console unit tests, and the browser test "an owner invites someone, who joins the staff from the link" at 320 and 1280px in light and dark (Chromium). The full browser suite was not run locally; CI runs it.
- `LOCK TABLE` is denied to the API login; serialise on an address with `pg_advisory_xact_lock(hashtextextended(...))` instead.
- The tenant isolation review signed off at P03 (TENANT_ISOLATION_REVIEW) predates the P04 staff tables. The outside review (GAP-033) must cover migrations 0012 to 0014 as well.

- The owner confirmed D-195 and merged #52 (D-042). P04-M2 part 2b-2 on `feat/p04-m2-staff-changes`: migration 0015 (`staff_suspensions`; `acting_as_staff()` now also needs no suspension; policies for staff to change other staff members' roles, suspensions and sessions; the trigger `staff_keeps_an_owner`), `change.rs` in the `staff` crate, approval kinds `staff.roles` and `staff.restore`, four routes under `/api/v1/staff/members/{id}/`, a `staff.email` notice to the member, and console pages for each change (`member-change-page.tsx`). Details in D-196, for the owner to confirm.
- Policies cannot ask `acting_as_staff()` about the table it reads (infinite recursion), so `staff_roles` and `staff_suspensions` are read by other staff through `staff_role_holders()`, which runs as the table owner. The owner login therefore needs `owner_read` on `staff_suspensions`.
- Policies on `sessions`, `users` and other shared tables run on everyone's queries. A new one starts with `in_staff_transaction()` (inlined, a setting) before `acting_as_staff()` (a function call): without it, each session lookup cost about 6 ms instead of 0.3 ms locally, and one Firefox browser test timed out in CI.
- The isolation guard now finds a policy on a person's tables that names the person but reaches others (`<> current_user_id()` or `staff_role_holders()`), unless listed word for word. Before, any mention of `current_user_id()` passed.
- The last-owner trigger also binds test helpers that change roles as the database admin. The Rust tests give a second owner first; the browser helpers `setStaffRoles` and `endAllStaffRoles` turn that one trigger off inside their own transaction.
- Tests: 5 new backend integration tests (146 in all pass), 9 console unit tests (293 in all pass), and the browser test "an owner changes a colleague's roles, suspends and restores them" at 320 and 1280px in light and dark (Chromium). After many files change, the first full unit run on this computer times out 3 or 4 first page loads; the next runs pass.

- The owner confirmed D-196 and merged #53 (D-043). P04-X2 on `feat/p04-x2-passkeys`: `webauthn-rs` 0.6 (MPL-2.0 allowed for its five crates only in `deny.toml`), migration 0016 (`passkeys`, `passkey_challenges`), `passkey.rs` in the `accounts` crate, nine routes, the Passkeys page under Security, a passkey button on sign-in and on the identity question. Details in D-197, for the owner to confirm.
- Browsers refuse passkeys on an IP address, so local development and the browser tests now use `localhost` (`WEB_ORIGIN`, Playwright's `baseURL`, `scripts/e2e.mjs`). A local `.env` that still says `127.0.0.1` must change to `http://localhost:5173` before passkeys work there.
- `webauthn-rs` asks for discouraged resident keys; the options are edited to require them, and the forced conditional mediation is removed, so the button opens the browser's own chooser.
- utoipa makes the operationId from the handler's name: two handlers called `list` in different files gave duplicate TypeScript names. Name handlers after what they do.
- WebKit in CI has `PublicKeyCredential` but no `navigator.credentials`; the first CI run failed 42 sign-in tests because the check read `navigator.credentials.get` directly. TypeScript calls both always present: never trust that for browser features.
- Python on Windows writes CRLF unless the file is opened with `newline=''`; a migration written that way changes its checksum.
- Tests: 5 new backend integration tests with a software authenticator (151 in all pass), 11 unit tests, and the browser test "a passkey signs in on its own" with Chromium's virtual authenticator at 320 and 1280px in light and dark (it is skipped in Firefox and WebKit, which have no virtual authenticator). The full Chromium browser suite passed, 256 tests. The full unit run on this computer failed 6 to 16 first page loads in three runs (each test stopped on "Loading…", and every failing file passes alone), while other programs were busy; CI decides.
- No real phone or computer has signed in with a passkey yet: that is a manual check in production (GAP-032).

- The owner confirmed D-197 and merged #54 (D-044), and asked to continue with P04-M3. It is built in four parts (D-198): the register and Organizer 360, states set by staff, controlled creation, the register of people.
- Part 1 on `feat/p04-m3-tenants`: migration 0017 with the first console functions of ADR 0010 (`console_tenants`, `console_tenant_people`, `console_tenant_owners`, `console_reveal_owner_email`), `tenant.rs` in the `staff` crate, `platform.tenants.read` and `platform.users.reveal`, four routes in `http/tenants.rs`, and the console pages "Organizers and workspaces" and Organizer 360 (Overview, People and access, Activity).
- Definer functions run as the schema's owner, which forced row-level security binds as well: each table they read needs an `owner_read` policy for that login. An aggregate without `GROUP BY` answers with one row even when its `WHERE` is false, so check the staff transaction in `HAVING`.
- `tenancy.rs` lists each console function by name. A new one needs its name there, a fixed search path and a check of `acting_as_staff()` that nothing widens.
- Tests: 4 new backend integration tests (`tenant_register.rs`) and the isolation guard with a tampered console function; 8 console unit tests; the browser test "staff find a workspace, masked, and see an owner's address only for a reason" at 320 and 1280px in light and dark, in Chromium, and in light mode in Firefox and WebKit.

- The owner confirmed D-198 and merged #55 (D-045), and asked for part 2.
- Part 2 on `feat/p04-m3-tenant-states`: migration 0018 with `console_set_tenant_state` and `new_id()`, `suspend_tenant`, `restore_tenant` and `carry_out_suspension` in `tenant.rs`, the request kind `tenant.suspend`, `platform.tenants.suspend` and `platform.tenants.restore`, two routes, the notices `workspace_suspended` and `workspace_restored` with their letters, and the console pages "Suspend workspace" and "Lift suspension" (`tenant-change-page.tsx`). Organizer 360 shows why and since when a workspace is suspended, and links to an open request; the approval page links to the workspace.
- Restriction is not built: nothing defines what it stops (D-290, asked). A security suspension applies at once, as D-147 says for containing an attack; the review afterwards is not built for it or for staff suspensions (GAP-061).
- In plpgsql, `IF NOT (a OR b)` does nothing when a value is NULL, because the test is unknown rather than false: wrap such a check in `coalesce(…, false)`. The database test found a suspension without a kind getting through.
- PostgreSQL 17 has no UUID version 7; rows a function adds get time-ordered ids from `new_id()`, because history pages and the queue go by id.
- Tests: 5 new backend integration tests (`tenant_states.rs`), 160 in all pass; 9 unit tests (`tenant-states.test.tsx`); the browser test "staff suspend a workspace for security and lift the suspension" at 320px light and 1280px dark in Chromium, Firefox and WebKit. The full unit run on this computer stopped 5 first page loads on "Loading…"; the five files pass alone.

- The owner confirmed D-199 and D-290 and merged #56 (D-046), and asked for part 3. Restriction is built with P05 and P12.
- Part 3 on `feat/p04-m3-tenant-create`: migration 0019 with `console_create_tenant`, `console_invite_tenant_owner`, `console_tenant_owner_invitation` and the internal `invite_tenant_owner`; `invitations.invited_by` may be empty, meaning Tick'Events sent it, and a trigger refuses that from the application's login. `create_tenant` and `invite_tenant_owner` in `tenant.rs`, `platform.tenants.create`, two routes, the notice `workspace_offered` with its letter, acceptance without a sender check for those invitations, and `fromPlatform` on a workspace's invitations. Console pages "Set up a workspace" and "Invite the owner again" (`tenant-create-page.tsx`); Organizer 360 shows "Waiting for its owner".
- The details are D-291 (D-101 to D-199 are used up; it is a product rule, so it takes the next number of that range).
- A definer function that reads `platform_events` needs its own `owner_read` policy there; without it the retry check saw nothing and refused the retry as a duplicate.
- Owner invitations are emails. In production there is no worker and no email yet (DEP-003, DEP-009), so a workspace set up there waits until both exist.
- Tests: 4 new backend integration tests (`tenant_creation.rs`); 10 unit tests (`tenant-creation.test.tsx`); the browser test "staff set up a workspace and its invited owner takes it" at 320px light and 1280px dark.

- The owner confirmed D-291 and merged #57 (D-047), and asked for part 4.
- Part 4 on `feat/p04-m3-people`: migration 0020 with `console_users`, `console_user_memberships`, `console_user_security`, `console_reveal_user_email`, `console_set_user_status` and `console_end_user_sessions`; `person.rs` in the `staff` crate; `platform.users.read` and `platform.users.restrict`; seven routes under `/api/v1/staff/people`; the notices `account_restricted`, `account_restored` and `signed_out_by_staff` with their letters. Console pages "Platform users" (`X05.people`, `people-page.tsx`), the person page (`person-page.tsx`) and "Restrict account", "Restore account" and "Sign out everywhere" (`person-change-page.tsx`). The reveal form is shared with Organizer 360 (`reveal-form.tsx`).
- The details are D-292; exports are asked in D-293 (Open).
- The account email sender now looks up an inactive account too: the restriction notice goes only while the account is restricted, and any other notice to an inactive account fails without sending.
- Platform history cannot name an ordinary account (row security on `users`), so its records say "an account", as workspace records say "a workspace".
- A test that keeps a workspace transaction open until `site.close()` holds the database and hangs the run: drop it first. A stopped run can leave the next one short of connections (`PoolTimedOut`); check `pg_stat_activity` and run again.
- Tests: 6 new backend integration tests (`people_register.rs`), 170 in all pass; 13 unit tests (`people.test.tsx`), 344 in all pass; the browser test "staff find an account by its address, restrict it and restore it" at 320px light and 1280px dark in Chromium, Firefox and WebKit; the tenant and console browser tests pass again.

- The owner confirmed D-292 and D-293 and merged #58 (D-048): P04-M3 is complete. They asked for P04-M4.
- P04-M4 part 1 on `feat/p04-m4-markets`: migration 0021 (`currencies`, `languages`, `markets`, its three lists and `market_prerequisites`, all staff-only platform tables, and `is_time_zone`); `staff/src/market.rs` with the moves of D-294 and the request kind `market.open`; `platform_markets.rs` with 15 routes; `platform.markets.manage` and `.activate` built; console pages for markets (register, prepare, details, state, checklist, activity), currencies and languages under a new Global configuration group.
- The details are D-294 (Implemented as recommended; for the owner to confirm).
- The ISO country list now lives once, in `core/src/country.rs`; profiles use it, and the frontend test compares `shared/forms/countries.ts` with it. Profiles and markets share the database's time zone rule, `is_time_zone`.
- Moving a market from planned to internal testing is not an opening and applies at once; pilot, restricted and active are openings and wait for a second person.
- Tests: 6 new backend integration tests (`markets.rs`), 176 in all pass; 11 unit tests (`markets.test.tsx`); the browser test "staff prepare a country, and opening it waits for approval" at 320px light and 1280px dark passes in Chromium, Firefox and WebKit. Lint, type check, build, size (123.2 KB of 150), developer text and licences pass. The full unit run fails 5 to 8 unrelated tests on this machine under load, as the unchanged `main` does too (BUG-004).
- The owner sent Development Prompt 010 (Phase 09, payments) with four concept images during this work. It is to be archived and added to the roadmap in a separate documentation change; Phase 09 itself waits for Phases 04 to 08 and the owner's approval.

**Next step:** the owner confirms D-294 and merges part 1 (migration 0021 runs in production). Then part 2 of P04-M4: the integration registry with encrypted secrets (P005 §24, §25), reusing the sealing in `accounts`.

- The owner confirmed D-294 and merged #59 (D-049), and asked for part 2. They also said #60 (Prompt 010 recorded) was merged; GitHub still showed it open when this part started.
- P04-M4 part 2 on `feat/p04-m4-integrations`: migration 0022 (`integrations`, `integration_credentials`, and a trigger that erases a waiting value when its request ends without being carried out); `staff/src/integration.rs`; the request kind `integration.credentials`; `platform_integrations.rs` with 8 routes; `platform.integrations.configure` built; console pages for the register and one entry (overview, credentials, activity) under Global configuration.
- The details are D-296, approved by the owner on 2026-12-28 (D-050), who also merged #60 (Prompts 010 and 011 recorded). Main was then merged into the branch to settle a conflict in the decision log.
- `accounts/src/sealed.rs` now seals against any context bytes and is public, so staff seal credentials with the same keys (`ENCRYPTION_KEYS`) as two-step secrets. `Staff::new` takes `Keys`.
- The application login has no SELECT on `integration_credentials.sealed` or `key_id`: nothing reads a credential back yet. The first adapter (P09) must add that grant deliberately.
- Fixed BUG-005: `useChange` announced success after a refused field in the currency and language forms. A request that answers `false` now says nothing.
- Tests: 5 new backend integration tests (`integrations.rs`), which search every answer, every table and the sealed bytes for the typed secret; 181 in all pass. 7 unit tests (`integrations.test.tsx`); the browser test "staff add a provider and its credentials wait for approval, unseen" at 320px light and 1280px dark in Chromium, Firefox and WebKit (with the markets test). The full frontend run still shows BUG-004.

**Next step:** the owner merges part 2 (migration 0022 runs in production), completing P04-M4. Then P04-M5.

- The owner merged #61: P04-M4 is complete. P04-M5 is built in four parts: plans, versions, prices and entitlements; subscriptions with the entitlement evaluation service; feature flags in the order of D-150; discounts and the calculator.
- Part 1 on `feat/p04-m5-plans`: migration 0023 (`plans`, `plan_versions`, `plan_prices`, `plan_entitlements`, staff-only, with the triggers `keep_published_plan_terms` and `only_draft_plan_terms`); `staff/src/plan.rs` with the 14 entitlement keys and the checks for publishing; the request kind `plan.publish`; `platform_plans.rs` with 10 routes; `platform.plans.read`, `.create` and `.publish` built; console pages for the register, one plan, one version and the draft editor, in a new Commercial group; `shared/forms/percent.ts` for rates in basis points.
- The details are D-304 (Implemented as recommended; for the owner to confirm).
- `SELECT … FOR UPDATE` on a plan needs an UPDATE grant, so `plans` keeps `updated_by` and `updated_at`, touched by every change to its versions.
- Prices on a version page are lists of facts, not a register: a register's phone cards show one value column, which would hide the fees at 320px.
- Tests: 5 new backend integration tests (`plans.rs`), 186 in all pass, with 6 unit tests in `plan.rs`; 11 unit tests (`plans.test.tsx`) and 3 in `percent.test.ts`; the browser test "staff draft a plan and its publication waits for a second person" at 320px light and 1280px dark in Chromium, Firefox and WebKit. Lint, type check, build, size (123.2 KB of 150), developer text, docs and licences pass. The full unit run fails the same 5 unrelated tests on this machine with or without this change (sign-in pages still loading at the 10-second limit); with two workers all 376 pass.

**Next step:** the owner reviews the pull request for part 1 and confirms D-304 (migration 0023 runs in production on merge). Then part 2: subscription records and the entitlement evaluation service.

- The owner confirmed D-304 and merged #62 (D-051), and asked for part 2.
- Part 2 on `feat/p04-m5-subscriptions`: migration 0024 (`tenant_subscriptions`, with `tenant_id` and forced policies, read by the workspace and changed only through `console_assign_plan` and `console_change_subscription`; `console_subscriptions`, `console_tenant_subscriptions`, `subscription_in_force` and `workspace_entitlements`); the crate `tickevents-entitlements`, which now holds the 14 entitlement keys that `plan.rs` uses; `staff/src/subscription.rs`; `platform.subscriptions.manage` built; `platform_subscriptions.rs` with 6 routes; console pages for the register and one workspace's plan in the Commercial group, linked from Organizer 360.
- The details are D-305, and the second definer exception in the isolation guard is D-306 (both approved on 2026-12-29, D-052). The guard matches `workspace_entitlements` by name, settings and its exact condition; do not widen it.
- A row lock under row security needs an UPDATE policy: the owner login has only `owner_read` on plan versions, so assigning a plan does not lock the version, which is harmless because retired versions keep their terms.
- A key between two rows of one tenant-owned table must pair `tenant_id`: `replaces` is `(tenant_id, replaces)` against `UNIQUE (tenant_id, id)`.
- Plan history records had no words since part 1 ("Something was changed on the platform"); they now have words, and a unit test checks every plan and subscription action has them.
- Python on Windows writes CRLF; files edited that way were turned back to LF before committing.
- Tests: 4 new backend integration tests (`subscriptions.rs`), 190 in all pass, with 7 unit tests in the entitlements crate and 5 in `subscription.rs`; 12 unit tests (`subscriptions.test.tsx`); the browser test "staff put a workspace on a plan, extend its trial and cancel it" at 320px light and 1280px dark in Chromium, Firefox and WebKit, with the plans and tenants browser tests again in Chromium. Lint, type check, build, size (123.2 KB of 150), developer text, docs and licences pass. The full unit run with two workers failed BUG-004's 5 sign-in tests while the backend suite ran alongside; those 5 files pass alone, so all 388 pass.

**Next step:** the owner reviews the pull request for part 2 and confirms D-305 and D-306 (migration 0024 runs in production on merge). Then part 3: feature flags in the order of D-150.

- The owner confirmed D-305 and D-306, merged #63 (D-052), and sent P012 (Phase 11, event operations) with eleven concept images, to follow "right after the current developments".
- On `docs/p012-record`: P012 archived word for word as `prompts/P012.md` without the Railway address (copied from the conversation by a script, so the text is exact); its section map and the images described in the prompt register; the P11 roadmap entry rewritten in P012's nine milestones; a new outline, [EVENT_OPERATIONS](../05-functional-modules/EVENT_OPERATIONS.md), instead of the forty files §127 lists; D-307 to D-320; GAP-062 (no malware scanning). Nothing is built.
- The one decision that touches a CLAUDE.md money rule is D-311: a recorded cash payment in an open cashier session would count as verified for its order. It needs the owner's explicit approval.
- One image greets a sample name; the register describes it that way.

**Next step:** the owner reviews the pull request for P012 and decides D-307 to D-320 before a Phase 11 plan. P04-M5 part 3 (feature flags in the order of D-150) continues on its own branch.

- The owner confirmed D-305 and D-306 and merged #63 (D-052), and asked to continue the current work before Phase 11.
- Part 3 on `feat/p04-m5-flags`: migration 0025 (`feature_flags` and `feature_flag_rules`, readable by every transaction and changed only by staff; `workspace_feature_rules`, with `tenant_id`, read by the workspace and changed only through `console_add_workspace_feature_rule` and `console_remove_workspace_feature_rule`; the trigger `keep_retired_feature_flags`); crate `tickevents-features` with the one flag service; staff methods in `feature.rs`; seven endpoints under `/api/v1/staff/features`; the console's "Feature flags" register and flag page.
- The details are D-321, and the choice of a read policy of `true` over a third definer exception is D-322 (approved by the owner on 2026-12-29, D-053, who also merged #64). The isolation guard lists both policies and the three console functions by name.
- The definer functions take the moment from the caller, so a flag's history keeps the order of the test clock; with the database's `now()` the records came out of order.
- `READ_BY_THE_APPLICATION` is empty, so every flag says it is read by nothing. A module adds its key there when it starts asking.
- Tests: 3 new backend integration tests (`features.rs`), 193 in all pass, with 5 unit tests in the features crate and 2 in `feature.rs`; 12 unit tests (`features.test.tsx`), 400 in all pass; the browser test "staff add a flag, give one workspace a rule, switch it and stop it" passes at 320px light and 1280px dark in Chromium, Firefox and WebKit.

- #65 conflicted with #64 in four documents; `main` was merged into the branch, keeping both sides (no force-push).

**Next step:** the owner merges #65 (migration 0025 runs in production). Part 4, discounts and the calculator, follows.

- The owner approved D-321 and D-322 and merged #64 (D-053), and asked for part 4 and for the conflicts of #65 to be settled. They were, by merging `main` into the branch.
- Part 4 is split in two pull requests. 4a on `feat/p04-m5-pricing`, branched from the flags branch so the documents do not conflict again: `tickevents_core::pricing` (the one calculator: four rounding rules and no default, a ticket's fee as its rate rounded once plus the fixed part, discounts by priority that stack only when they all say so, a result below zero refused); `Staff::plan_quote` in `quote.rs`; `POST /api/v1/staff/plans/{id}/versions/{version}/quote` for `platform.plans.read`; "Work out a quote" on a plan version; the kinds of money and later contracts in FINANCIAL_INTEGRITY. No migration.
- The details are D-323 (Implemented as recommended; for the owner to confirm).
- Tests: 7 unit tests in `pricing.rs`, two of them generated across every currency; 2 new backend integration tests (`quotes.rs`); 3 unit tests (`quote.test.tsx`); the plans browser test now works out a quote at 320px and 1280px.

**Next step:** the owner merges #65, then reviews the pull request for part 4a and confirms D-323. Then 4b: the discount register, where every discount needs a second person's approval, feeding the same calculator.

- The owner approved D-323 and merged #65 and #66 (D-054). #66 had been opened against the flags branch, so it landed there; #67 (`feat/p04-m5-calculator`, `main` plus the same commit) brings the calculator to `main`.
- Part 4b on `feat/p04-m5-discounts`, branched from `feat/p04-m5-calculator`: migration 0026 (`commercial_adjustments`, a platform register that only staff read, with a trigger that keeps terms fixed and allows only pending to approved and approved to ended; `workspace_commercial_adjustments`, with `tenant_id`; three `console_*` functions for the workspace link and its history). The approval kind `discount.grant`, with a separate right to decide (`Kind::decision`). Two rights, `platform.discounts.request` and `platform.discounts.approve`, for the platform owner and the finance administrator. The register and discount pages in the console, the link from a request to its discount, and quotes that can include the approved discounts in force for a plan, one workspace or one country. The workspace picker moved to `choice-fields.tsx`, shared by flags and discounts.
- The details are D-324 (Implemented as recommended; for the owner to confirm). The isolation guard lists the new table, its three policies and the three functions by name.
- Tests: 3 new backend integration tests (`discounts.rs`, including the cross-tenant negative test), 198 in all pass, with 4 unit tests in `discount.rs`; 9 unit tests (`discounts.test.tsx`), 412 in all pass; the browser test "staff ask a second person for a discount for one workspace, and take the request back" passes at 320px light and 1280px dark in Chromium, WebKit and Firefox. Approving and carrying out a discount are covered by the backend tests, since a browser test has one person.
- Known limits, stated in the console: the most-uses figure is recorded only, since orders and invoices do not exist yet; promotion codes for tickets stay in P11.

**Next step:** the owner merges #67, then reviews the pull request for part 4b, confirms D-324 and merges it. That completes P04-M5 in code; the milestone report and P04-M6 wait for the owner's approval.

- The owner approved D-324 and merged #67 and #68 (D-055). #68 was opened against `feat/p04-m5-calculator`, so it landed there, as #66 had; `feat/p04-m5-discounts-main` is `main` plus the same commit, with identical files, and records D-055. In future, a stacked pull request is retargeted to `main` as soon as the one beneath it merges, before the owner merges it.

**Next step:** the owner merges the pull request from `feat/p04-m5-discounts-main`, which runs migration 0026 in production and completes P04-M5 on `main`. Then the P04-M6 plan (verification queue, legal documents with versions and acceptance) is drafted for review.

- P04-M6 is split in three parts in the plan row: legal documents; acceptance; the verification queue (D-164). Part 1 on `feat/p04-m6-legal`, branched from `feat/p04-m5-discounts-main`: migration 0027 (`legal_documents`, one for each kind, audience and country; `legal_document_versions`, with a trigger that keeps published rows fixed, one draft per document, and a check that a published version's review covers its revision; staff-only policies, no delete). The approval kind `legal.publish` and the right `platform.legal.manage` (platform owner, compliance administrator). `legal.rs` in the staff crate; `platform_legal.rs` with nine endpoints; the register, document, version and draft pages in the console; the link from a request to its version.
- The details are D-325 (approved, D-056). The isolation guard lists both tables and their six policies.
- Tests: 2 new backend integration tests (`legal.rs`, including a workspace-transaction negative check), 200 in all pass, with 4 unit tests in `legal.rs`; 11 unit tests (`legal.test.tsx`), 423 in all pass; the browser test `legal.spec.ts` adds a document, records the review, asks to publish and takes the request back; it passes at 320px light and 1280px dark in Chromium, WebKit and Firefox. Approving and carrying out a publication are covered by the backend tests, since a browser test has one person.
- Known limits, stated in the console: nobody is asked to accept anything until part 2; one text per version; the texts themselves need legal advice (GAP-040).

**Next step:** the owner merges the pull request from `feat/p04-m5-discounts-main`; the part 1 pull request is then retargeted to `main`. The owner confirms D-325 and merges it (migration 0027 runs in production). Part 2, acceptance, follows.

- The owner approved D-325 and merged #69 (D-056), which was squashed onto `main`. #70 was stacked on it; `main` was merged into `feat/p04-m6-legal` keeping the branch's files (they already held #69's), and #70 was retargeted to `main`.

**Next step:** the owner merges #70 (migration 0027 runs in production). Part 2, acceptance, follows.

- Part 2 on `feat/p04-m6-acceptance`, branched from `feat/p04-m6-legal`: migration 0028 (published versions and their documents readable by every transaction, drafts not; `legal_acceptances`, the person's own rows, read by staff, insert only, with a trigger that accepts only a published, started version asking for account acceptance). A new crate `tickevents-legal` (published versions, the version in force, what an account is asked, recording acceptance) used by accounts and staff; the `Legal` service in the app state. Five endpoints: three public (`/api/v1/legal…`), two for the signed-in person (`/api/v1/account/legal`, `…/acceptances`); registration takes `acceptedVersions`. Web: public pages at `/legal` with a footer link, the box on the registration form only while something is asked, a dialog in every signed-in area for versions not yet accepted, the count on each version and a person's acceptances in the console.
- The details are D-326 (Implemented as recommended; for the owner to confirm), with one open question: whether an account that has not accepted the version in force is stopped until it does. Built not to block.
- Tests: 1 new backend integration test (`accounts_accept_the_versions_in_force_and_the_record_never_changes`), the workspace check updated for public published versions, 201 in all pass, with 4 unit tests in the legal crate; 12 new unit tests (`features/legal/legal.test.tsx` and two console tests), 435 in all pass; the browser test for public pages, the prompt and the form passes at 320px light and 1280px dark in Chromium, WebKit and Firefox, with the API's answers for an asked version stood in, since publishing one would ask every other test's accounts. The registration, account, layout and people browser tests still pass.
- The disk filled during the session; the Rust incremental build cache (23.5 GB, rebuilt on demand) was cleared.

**Next step:** the owner merges #70; the part 2 pull request is then retargeted to `main`. The owner confirms D-326 and answers its question. Part 3, the verification queue, follows.

- The owner approved D-326 and merged #70 (D-057); the question of blocking was not answered, so acceptance stays non-blocking. `main` was merged into `feat/p04-m6-acceptance` keeping its files, and #71 was retargeted to `main`.

**Next step:** the owner merges #71 (migration 0028 runs in production). Part 3, the verification queue, follows.

- Part 3 is split in two in the plan row: 3a, organizer types and requirements configured in the console; 3b, verification cases per workspace with the queue, decisions, reasons and evidence.
- Part 3a on `feat/p04-m6-verification-rules`, branched from `feat/p04-m6-acceptance` (stacked on #71): migration 0029 (`organizer_types`, `verification_requirements`, staff only; a requirement's only change is retiring it, for good, kept by column grants and a policy). The permissions `platform.verification.review` and `platform.verification.approve` enter the code (platform owner, compliance administrator, D-287). Seven endpoints under `/api/v1/staff/verification`: the registers, what applies to a type, country, plan and ticket selling, adding and changing a type, adding and retiring a requirement, and the history of either. One function decides what applies (`requirement_applies`), for onboarding and the queue to call. Web: "Verification" in the console's Platform group, with organizer types, requirements and a check of what applies; each row's menu opens its details and history, or the change staff may make.
- No types or requirements are seeded: staff enter the thirteen types of P006 §8 and their groups, so no mapping is invented in code.
- The details are D-327 (Implemented as recommended; for the owner to confirm). Confirming it also approves the console half of D-164, which is still Proposed; the onboarding half stays with P05-M2.
- Tests: 3 new backend integration tests (`verification.rs`), the isolation guard (46 platform tables, policies word for word), the endpoint list (183) and the permission map updated; 1 new unit test in the staff crate. 10 new frontend unit tests (`verification.test.tsx`), 445 in all pass. A new browser test passes at 320px light and 1280px dark in Chromium, WebKit and Firefox. It found that a read-only dialog could not be scrolled from the keyboard at 320px; the details end with a Close button.

**Next step:** the owner merges #71, then confirms D-327 and merges part 3a (migration 0029). Part 3b, the queue of cases, follows.

- The owner approved D-327 and merged #71 (D-058), which also approves the console half of D-164. `main` was merged into `feat/p04-m6-verification-rules` keeping its files (the diff with the old base was empty), and #72 was retargeted to `main`.
- Part 3b on the same branch, so #72 carries all of part 3: migration 0030 (`verification_cases`, `verification_case_requirements`, `verification_case_steps`, tenant-owned, every foreign key between them carrying the tenant; at most one open case per workspace; the workspace reads its own rows and writes none; five `console_*` functions named in the isolation guard). A new module `case.rs` in the staff crate holds the transitions and who may take each step. Five endpoints: the queue, opening a case, one case, taking a step, and the staff who may review. Web: a Cases tab first on the Verification page (filters by status and reviewer, paging, "Open a case"), and a page per case with its facts, what it asks for, the steps the reader may take now, and every step taken. The workspace's own history names each step as done by Tick'Events.
- The details are D-328, approved by the owner on 2026-12-30 (D-059). Evidence is words only; documents arrive with P05-M4, which adds the organizer's side to these same cases.
- Tests: 3 new backend integration tests (`verification.rs`, including the cross-tenant negative test), the isolation guard and the endpoint list (188) updated, 2 new unit tests in the staff crate; 5 new frontend unit tests and the earlier ones moved to the types tab (450 in all pass); a second browser test (open a case, record what was received, review, verify, read the history and the queue) passes at 320px light and 1280px dark in Chromium, WebKit and Firefox. It found that the queue hid the workspace on a phone; the workspace now sits under the case number.

**Next step:** the owner merges #72 (migrations 0029 and 0030 run in production). M7 (support cases, announcements, templates) follows.

- The owner merged #72 (2026-12-31), so P04-M6 is complete in code. M7 is built in three parts, one pull request each: support cases; announcements and banners; template versions.
- Part 1 on `feat/p04-m7-support`, from `main`: migration 0031 (`support_cases`, `support_case_messages`, `support_case_notes`, `support_case_events`). A case belongs to the person who opened it, not to a workspace, because `TenantTx` refuses suspended and closed workspaces and their owners still need help; a case may name a workspace where the person is an active member, and that grants nobody else anything. Internal notes have no application policy at all. Staff reach every table only through seven `console_*` functions named in the guard. New crate `tickevents-support` (the person's side, statuses and transitions); staff side in `staff/src/support.rs`; permission `platform.support.manage` (owner, operations, support).
- Screens: `/account/support` (list, new case, case with reply and close) and the console Operations group with the queue and a case page (steps from `allowed`, reply with "wait for their answer", notes, history). `TextAreaField` joins the shared form fields; `.message-body` keeps line breaks. `orFault` now takes how a refusal is put in words.
- Emails `support_replied` and `support_resolved` name the case (S-12) and link to it, never the words.
- The details are D-329, approved by the owner on 2026-12-31 (D-060). Not in this part: attachments (P05), support access to workspace data (§28, D-217), a contact route for people who cannot sign in (DEP-009).
- Tests: 4 new backend integration tests (`support.rs`: the whole journey with emails and history, nobody else reading or moving a case including direct SQL and the daily limit, only the right staff roles, no reconfirmation); the isolation guard, the endpoint list (199) and the owner's permission list updated; the full backend suite passed except that list, now fixed and passing. 20 new frontend unit tests (`support/support.test.tsx`, `console/support.test.tsx`). A new browser test (`support.spec.ts`) at 320px light and 1280px dark passes in Chromium and Firefox, and at 320px in WebKit. Lint, clippy, formatting and the saved queries pass; all 470 unit tests pass two files at a time.
- **Not passing on this computer:** with about 2 GB of memory free, the full unit run with every file at once timed out on the first page of 8 files (10 seconds), and WebKit ran every action in 2 to 4 seconds. So the support test at 1280px in WebKit ran out of its 3 minutes, and the older staff invitation and workspace role tests in WebKit failed at changing steps. The full three-browser run (CI=1) had 822 passed, 10 failed (all WebKit, in those older tests) and 32 skipped, in 3.9 hours. CI on Linux runs all three browsers on the pull request and decides.

**Next step:** CI passes on the part 1 pull request and the owner merges it (migration 0031 runs in production). Part 2, announcements and banners, follows.

## Session 003: 2026-12-13, Phase 01 under P002

**Goal:** push earlier work, then close the gap between the foundation and Development Prompt 002.

**Done**

- Pushed `feat/p01-foundation` (D-016); the owner opened pull request 1.
- Pushed `feat/p01-brand-foundation` (D-017).
- On `feat/p01-brand-foundation`: foundation screen, themes, tokens, the approved "TE" logo and icons, public status endpoint, configurable limits, better failure handling, web server and container files, Railway preparation, PWA strategy and Phase 02 plan.
- Results are in [PROJECT_STATUS](PROJECT_STATUS.md#phase-01-acceptance).

**Not done, and why**

- CI results must come from the owner, because GitHub's command-line tool is not installed here (GAP-022). The first run never started, because the account's Actions allowance was blocked by billing. Run 2 passed all five jobs, and pull request 1 was merged.
- The web image and Caddyfile have not been seen to work. Both were later proven in CI. Run 5 on `main` first failed while starting the database container; a re-run passed.
- `.railway/railway.ts` is not written. It needs a package and a real project.

**What the next session must know**

1. Run and job results can be read without sign-in, because the repository is public: `https://api.github.com/repos/Jemwanzs/Tick-Events/actions/runs`. Logs need sign-in.
2. The logo has white lettering, so the header is Midnight Black in both themes. Since P02-M9 the interface follows the logo palette (D-024; values approved, D-125 and D-025). Brand colours (`--brand-*`) are for brand moments only; components use the semantic tokens.
3. Browser tests build the web app twice: `dist` is the normal build, `.local/web-diagnostics` has connection details.
4. The full three-browser run takes 8 to 15 minutes here. `CI=1` turns on Firefox and WebKit; without it only Chromium runs.
5. First-load JavaScript is about 109 KB compressed, against a proposed 150 KB budget.

**Next step:** owner decisions listed in [PROJECT_STATUS](PROJECT_STATUS.md#decisions-needed-now). Phase 01 is complete and Phase 02 approved (D-018).

## Session 002: 2026-12-12, Phase 01

**Goal:** build the approved full-stack foundation.

**Done**

- Pushed Phase 00 to `main` and recorded approval (D-015).
- Built the API, database logins and migration, web skeleton, tests, CI workflow and container file on `feat/p01-foundation`.
- Results for each criterion are in [PROJECT_STATUS](PROJECT_STATUS.md#phase-01-acceptance).

**Not done, and why**

- The branch is not pushed, because that needs approval. CI has therefore never run.
- The container and `compose.yaml` are untested, because Docker does not start on this computer.

**Uncertain:** the first CI run may expose differences on Linux, in Firefox or in WebKit. The container's stop behaviour is checked only there.

**What the next session must know**

1. This computer still has Node.js 22.16.0 (GAP-019). The previous session used a temporary copy of version 24.
2. The project database runs on port 5433, separate from the PostgreSQL server already on 5432. Stop it with `npm run db:stop`.
3. Disk space is nearly exhausted (GAP-020). `backend/target` can be deleted safely and rebuilds.
4. TypeScript stays on 5.9 until the linter and type generator support 7.
5. The first-load JavaScript is already about 108 KB compressed, against a proposed 150 KB budget. Watch this in Phase 02.
6. PostgreSQL 17 is a Phase 01 choice. Review it before the first staging database (D-107).

**Next step:** after approval, push, open the pull request, make CI pass, then submit the final Phase 01 report. Do not start Phase 02 before approval.

## Session 001: 2026-12-12, Phase 00

**Goal:** initialize the project and write the documentation baseline from Development Prompt 001.

**Found**

- The local folder was empty and not a Git repository.
- The GitHub repository is private, reachable and has no commits.

**Done**

- Initialized Git on `main` and linked `origin`.
- Wrote root guidance files and the documentation in `docs/`.
- Stored two brand boards as reference material.
- Checked links and identifiers, calculated colour contrast, and checked the financial arithmetic.
- Did initial desk research on Kenyan rules, Railway limits and library versions.

**Not done, on purpose**

- No application code, deployment, push or GitHub settings change.
- No accepted ADRs, because the recommendations are not approved yet.

**Waiting for the owner**

See "Decisions needed now" in [PROJECT_STATUS](PROJECT_STATUS.md#decisions-needed-now).

**What the next session must know**

1. Do not start Phase 01 without recorded approval. Once given, update the decision log first, then write the queued [ADRs](../adr/README.md).
2. Local tool problems: see session 002.
3. Library versions in [TECHNOLOGY_STACK](../04-architecture/TECHNOLOGY_STACK.md) were read on 2026-12-12 and will be out of date.
4. Two traps to remember: the database's default login can bypass row-level security, and iPhone browsers need a bundled QR decoder.
5. The payment design depends on D-201. Do not choose a provider in code before it is settled.
6. The earlier concept document was seen only in part (GAP-004). Ask for the full version before specifying P05 onwards.

**Branch and commit:** `main`; see `git log`. Not pushed.

## Template

```text
## Session NNN: date, phase
Goal:
Done:
Not done, and why:
Tests run and results:
Broken or uncertain:
Decisions needed:
Next step:
Branch and commit:
```
