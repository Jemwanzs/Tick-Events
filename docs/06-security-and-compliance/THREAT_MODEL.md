# Threat model

**Status:** Initial version, before implementation. Threat list from P001 §12; ratings and added threats are Proposed. Review at the start of P03, P08, P09 and P10, and after any incident.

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

## Accepted limits

- A genuine pass can be shared before use. The first person to scan it gets in. Identity checks at the gate are an organizer choice.
- Determined staff collusion can be detected more reliably than prevented.

Residual risk is assessed when controls are built, not now.
