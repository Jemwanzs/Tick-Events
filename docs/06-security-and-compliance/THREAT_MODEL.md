# Threat model

**Status:** Initial version, before implementation. Threat list from P001 §12; ratings and added threats are Proposed. The [console threats](#platform-owner-console-p04-m1) were added at the start of P04. Review at the start of P03, P04, P08, P09 and P10, and after any incident.

## What needs protecting

Ticket money and payout details; admission rights; attendee personal data; organizer commercial data; credentials and keys; event-day availability.

## Trust boundaries

Browser to API; scanner device to API; payment provider to callback endpoint; API to database; tenant to tenant; organizer to platform staff; CI to production.

## Threats

Impact and likelihood are judgements before controls: H, M or L.

| ID | Threat | Example | Impact | Likelihood | Main controls | Verification | Phase |
|---|---|---|---|---|---|---|---|
| T-01 | Cross-tenant data exposure | Changing an ID in a request | H | H | Membership check, row-level security, composite keys | TEN-1 to TEN-7 | P03 |
| T-02 | Unauthorized ticket generation | Guessing a code; staff issuing free tickets | H | M | Random credentials, issue only from confirmed orders, audited complimentary tickets | TKT-2, TKT-6 | P08 |
| T-03 | Duplicate admission | Screenshot shared; two gates at once | H | H | Atomic entitlement update | ACC-1, ACC-2 | P10 |
| T-04 | Callback manipulation | Forged success message | H | H | Verification, direct query, amount match | PAY-2, PAY-4 | P09 |
| T-05 | Duplicate payment processing | Repeated callback | H | H | Unique references, idempotency | PAY-3 | P09 |
| T-06 | Account takeover | Reused password; phishing | H | H | Breach check, multi-factor, rate limits, alerts | S-5, login tests | P03 |
| T-07 | Privilege escalation | Editing own role | H | M | Backend authorization; cannot grant more than you hold | S-2, role tests | P03 |
| T-08 | Unauthorized refunds | Staff refund a friend | H | M | Maker-checker, limits, refund only to the original payer where possible | FIN-D, approval tests | P09 |
| T-09 | Data leakage | Data in logs, exports, public API | H | M | Minimal fields, export permission, log filtering | S-9 | P03 on |
| T-10 | Malicious uploads | Script inside an image | M | M | Re-encoding, separate domain | S-8 | P05 |
| T-11 | Automated abuse | Bots buying or holding stock | M | H | Rate limits, hold limits, purchase limits | Load and abuse tests | P08 |
| T-12 | Insider misuse | Staff browsing attendee data | H | M | Hidden by default, reason, audit, time limit | Console tests | P04 |
| T-13 | Payout diversion (added) | Attacker changes the payout account | H | M | Re-confirmation, second approver, delay, notices | PAY tests | P09 |
| T-14 | Fraudulent events (added) | Fake concert sells tickets | H | H | Organizer verification, reporting, provider hold | Process review | P07, P09 |
| T-15 | Manual code guessing (added) | Trying codes at a gate | M | M | Per-device limits, event scope, alerts | ACC-5 | P10 |
| T-16 | Lost or shared scanner (added) | Stolen phone scans or reads names | M | H | Device blocking, short access, minimal data | ACC-3 | P10 |
| T-17 | Event-day outage (added) | Host, network or provider failure | H | M | Capacity tests, runbook, venue procedure | Drill in P13 | P10, P13 |
| T-18 | Supply chain compromise (added) | Malicious package | H | L | Pinning, review, scanning | S-4 | P01 on |
| T-19 | Registration QR replaced (added) | Sticker with a fake payment page | M | M | Clear domain, guidance to organizers | Organizer guide | P07 |
| T-20 | Event times or venue altered (added) | Compromised organizer misleads buyers | M | L | Audit, notice on material changes | Event tests | P06 |

## Platform owner console (P04-M1)

Added at the start of Phase 04, as P005 §43 (04.1) asks. The console is where one stolen or misused account could reach every workspace, so its threats are listed on their own. Controls marked "built" exist now; the others are built in the milestone named. Ratings are judgements before controls.

| ID | Threat | Example | Impact | Likelihood | Main controls | Verification | Milestone |
|---|---|---|---|---|---|---|---|
| T-21 | A customer reaches the console | A workspace owner guesses a console address or calls a staff route | H | M | Built: staff accounts belong to no workspace (D-140); every staff route answers like a missing address unless a staff role is confirmed in the same transaction; the browser menu only mirrors the API | Staff integration tests; console browser test | P04-M1 |
| T-22 | Stolen staff session | Phishing, an unlocked laptop | H | M | Built: two-step sign-in is required for staff in the database, staff sessions are short, a lost role ends at the next request. Built (P04-M2): changing a setting and deciding on or carrying out a request need identity confirmed in the last 15 minutes; session limits are platform settings, and loosening them needs approval (D-189) | Staff session tests | P04-M1, M2 |
| T-23 | Staff raise their own rights | Adding a role to oneself; appointing an accomplice | H | M | Nobody grants what they do not hold, nobody changes their own roles, the last owner cannot be removed, owner changes need a second person (D-147) | Approval and staff tests | P04-M2 |
| T-24 | One person approves alone | Two accounts of the same person; approving one's own request | H | M | Built (P04-M2): one request engine (ADR 0008); the requester is never the approver, which the database also refuses; single-approver wait of 24 hours with notice to every owner, recorded as such (D-148) | P005 §44 approval tests (`approvals.rs`) | P04-M2 |
| T-25 | Console used as a way round tenant isolation | A console query that reads every column of every workspace | H | M | Named, narrow functions only; no tenant policy mentions staff (ADR 0010, D-188) | Isolation suite against console paths; schema test | P04-M3 |
| T-26 | Staff browse personal data | Looking up a famous attendee or a rival organizer | H | M | Masked by default; a reveal needs a permission and a reason and leaves a record (P04-A6); support access is time-limited and visible to the workspace (D-217) | Reveal tests | P04-M3, M7 |
| T-27 | Integration secrets leak | A secret in an answer, a log or a screenshot | H | M | Built (D-296): sealed with AES-256-GCM under keys outside the database, bound to their row, in a table no list reads; the application login is granted no read of the sealed value at all; shown never, only replaced or revoked; new ones need a second person; a value that waited in vain or was replaced is erased; history and requests name fields only | `integration/integrations.rs`: every answer, every table and the sealed bytes are searched for the typed secret | P04-M4 |
| T-28 | Wrong prices or plans published | A typo in a minor-unit amount; editing a plan customers agreed to | H | M | Published versions cannot change; prices need a second person; integer minor units and basis points (D-149) | Money and version tests | P04-M5 |
| T-29 | A flag or setting opens what a permission refuses | A rollout rule turns on a feature for a role that lacks it | H | L | Flags can only narrow (ADR 0009); an unknown flag is off | Generated access-check test | P04-M5 |
| T-30 | Misleading health or figures | A green light with no check behind it; a zero for data that does not exist | M | M | Every figure has a source and a definition; "Not available yet" where there is none (P04-A13) | Dashboard tests | P04-M8 |
| T-31 | Suspension harms ticket holders | Suspending an organizer cancels valid passes | H | L | Suspension stops sales and keeps existing passes (D-227); no link between subscription state and admission | Suspension tests | P04-M3 |
| T-32 | Platform history altered or hidden | A staff member removes the record of what they did | H | L | Built: the application login may read `platform_events` and nothing more; since P04-M2 it may also add records as the staff member acting, never change or delete them. History readers are limited (D-176) | Staff integration tests | P04-M1 |

## Accepted limits

- A genuine pass can be shared before use. The first person to scan it gets in. Identity checks at the gate are an organizer choice.
- Determined staff collusion can be detected more reliably than prevented.

Residual risk is assessed when controls are built, not now.
