# Gap register

**Status:** Current on 2026-12-17. Gaps are missing facts, assets or access. Choices to be made are in the [decision log](DECISION_LOG.md).

| ID | Gap | Effect | Needed by | Owner | Status |
|---|---|---|---|---|---|
| GAP-001 | The approved logo exists only as two pictures (PNG) for dark backgrounds. Missing: vector files, a version for light backgrounds, a single-colour version | Logo needs a dark surface; printing and large sizes are limited | P02 | Owner | Open |
| GAP-002 | No SyncScore Limited logo file | Endorsement is text only | P07 | Owner | Open |
| GAP-003 | No licensed default images; mockup photos have no recorded licence | Templates cannot ship with photos | P07 | Owner | Open |
| GAP-004 | The earlier concept document was seen only as screenshots. Its sections run to at least 40, and most were not supplied | Requirements may be missing from this baseline | Before P05 | Owner | Open |
| GAP-005 | The local folder name contains an apostrophe, inside a user folder with a space | Phase 01 commands were tested in this folder and work. Outside tools may still fail | Optional | Owner | Closed |
| GAP-006 | Trademark, domain and social handles not checked | Name may have to change | Public branding | Management | Open |
| GAP-007 | No legal adviser or accountant identified | Blocks P09 | Now | Management | Open |
| GAP-008 | Revenue split and cost breakdown missing from the financial model | Model cannot be validated | Funding decisions | Management | Open |
| GAP-009 | No market or competitor research | Pricing and MVP rest on assumption | Before P05 | Management | Open |
| GAP-010 | No user research | Personas and journeys are assumptions | Before P05 | Owner | Open |
| GAP-011 | Team, budget and dates unknown | No schedule can be committed | P01 approval | Owner | Open |
| GAP-012 | The Outfit files in use cover Latin and extended Latin only. Its digits have different widths, and a tabular option has not been checked | Fallback fonts for other scripts; figures may not line up in tables | P02 | Engineering | Open |
| GAP-013 | No security contact or incident contacts | Reports may be missed | First pilot | Owner | Open |
| GAP-014 | No licence or ownership wording approved by counsel | README holds a plain statement only | Before outside contributors | Management | Open |
| GAP-015 | Partner, sponsor and exhibitor requirements too thin | Portal cannot be specified | P11 | Owner | Open |
| GAP-016 | Host's encryption at rest and data processing terms not reviewed | Security and privacy claims unproven | First staging | Engineering, counsel | Open |
| GAP-017 | `main` had no enforced branch rules | Ruleset active since 2026-12-13: pull request required, five CI checks required (from GitHub Actions only), no deletion or force-push. Verified through the GitHub API | Done | Owner | Closed |
| GAP-018 | Docker Desktop's engine would not start on the development machine | Fixed by the owner on 2026-12-13. The Docker database setup now also starts here | Done | Owner | Closed |
| GAP-019 | The development machine still has Node.js 22.16.0. Phase 01 was tested with a portable Node.js 24.24.0 | Commands may fail until version 24 is installed | Now | Owner | Open |
| GAP-021 | The web image and [Caddyfile](../../apps/web/Caddyfile) had never been built or run | Built, run and checked in CI on pull request 2 and on `main` (run 5, attempt 2) | Done | Engineering | Closed |
| GAP-022 | CI logs could not be read from the development environment | GitHub CLI installed and signed in on 2026-12-13 | Done | Owner | Closed |
| GAP-020 | The development disk is 98% full, with about 10 GB free | Builds will fail when it fills; may also affect Docker | Now | Owner | Open |
| GAP-023 | The owner's personal email address is in the public commit history | It can be read and collected by anyone | Now | Owner | Open |
| GAP-024 | All interface text is in one file, so the public build also carries the text of developer pages (connection details, gallery), though not their code | Harmless text, but visitors can download it | P02-M8, with translation | Engineering | Closed 2026-12-14: developer text has its own catalogue, which only developer pages import; `npm run check:developer-text` checks each build (P02-M8) |
| GAP-025 | GLOBALIZATION promises a CI search for hardcoded `KES`, `+254` and `Africa/Nairobi`; it does not exist | A market default could slip into code unnoticed | Next pull request after P02-M4 | Engineering | Closed 2026-12-13: `npm run check:market` (pull request #8) |
| GAP-026 | No combobox. The time-zone field is a native list of about 400 entries, which is slow to search on a phone | Choosing a zone is tedious, though it works by keyboard and touch | When a screen with a time-zone field is built (event setup, P05) | Engineering | Open |
| GAP-027 | Error messages put the field label inside a sentence in lower case ("Enter the ticket price"). Right for English; wrong for languages that capitalise nouns, such as German | A translation would need its own rule, or messages written per field | When a second language is added | Engineering | Open |
| GAP-028 | The page description in `index.html` and the app manifest are fixed English files, outside the catalogues | Search results and installed-app names stay English in another language | When a second language is added | Engineering | Open |
| GAP-029 | The Railway web service runs the Vite development server, which includes the developer pages and none of the security headers, and listens only inside its container | If given an address it would show developer pages without the content security policy; as set up it probably serves nothing | Now (D-126); it has no public address today | Owner | Closed 2026-12-14: the service now builds and serves the tested web image (D-126) |
| GAP-030 | The Railway web service deploys every push to `main` without waiting for the CI checks | A change that fails CI could still go live | Now (D-126) | Owner: turn on "Wait for CI" in the Railway dashboard | Closed 2026-12-14: the owner turned on "Wait for CI" |
| GAP-031 | With text doubled at 320px, labels in the phone bar split inside words ("Das-hbo-ard") | Still usable and fully shown, but hard to read for people who enlarge text | P05, with the real workspace | Engineering | Open |
| GAP-032 | No check with a screen reader, a real phone or real Safari has been done. Browser engines on a computer stand in for them | Faults that only appear there are unknown; P02-A3 is only partly met | First pilot (D-027) | Owner: lend devices or name a tester; Engineering: prepare the steps | Open |
| GAP-033 | No named person to review tenant isolation independently. The owner wants the reviewer to be someone assigned in the system (D-029). That settles how access is given later, but the review itself reads code and database rules, so it still needs a real person with those skills | P03-A8 cannot be met, and an error in our own thinking could go unseen | P03-M8 | Owner: name a person with PostgreSQL and security experience who did not build it | Open |
| GAP-034 | The TLS library `rustls` discourages our cryptography provider, `ring`, because it has no post-quantum key exchange. SQLx uses the same one | None today: the connections use current TLS. Recorded traffic might be readable decades from now. One warning is silenced in `resend.rs` | Before production: weigh `aws-lc-rs`, a larger C library, for both uses | Engineering | Open |
| GAP-035 | Bounces and complaints are not received from Resend | A wrong address looks delivered to us, and repeated bounces harm the sender's standing | Before the first pilot; needs a public address for the callback | Engineering | Open |
| GAP-036 | Railway documents `X-Real-IP` as the visitor's address, but not that it replaces one a visitor sends | If it does not, an attacker could avoid the limits per address. Those per account would still hold | Before the API is hosted: send a false header and see what arrives | Engineering | Open |
| GAP-037 | The list of sessions shows the device and time, but not the place that the [plan](../07-development/PHASE_03_PLAN.md#user-journeys) mentions | A person has one clue less to recognise a session. A place needs a location database or an outside service, and means keeping more personal data | Decide before the first pilot (D-135) | Product owner | Open |
| GAP-038 | Accounts whose address was never confirmed are kept for ever | They hold the name and address of people who may never have asked for one | Remove them after a period set with D-215 | Engineering | Open |
| GAP-039 | A signed-in person cannot change their password or address. Only recovery by email changes the password | Slower, but safe | P03-M6, with confirming identity again, for the password; address with account settings in P05 | Engineering | Open |
