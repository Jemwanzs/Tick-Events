# MVP scope

**Status:** Proposed. Needs approval as D-204.

## The test for inclusion

The MVP must let a Kenyan organizer, without developer help, publish a free or paid event, sell or register, issue passes, admit people securely and account for the money. Anything that does not serve that path waits.

## Scope

| Area | In the MVP | After the MVP | Future |
|---|---|---|---|
| Onboarding | Self-service sign-up, workspace, team invitations | Agency multi-workspace | Enterprise single sign-on |
| Event types | Free, paid, public, private; single and multi-day; physical, virtual by link, hybrid | Invitation-only, approval-based, recurring | Integrated streaming |
| Event Studio | Quick and Advanced modes, autosave, basic templates | Template library per segment | AI assistance |
| Registration forms | Standard and custom fields | Conditional logic | |
| Tickets | Custom categories, prices, quantities, sale windows, limits | Promotion codes, bundles, waitlists, transfers | Seat maps |
| Design | Logo, colours, banner upload, default pass and page templates | Poster and badge editor | |
| Marketplace | Event page, search, basic filters | Promoted listings, recommendations | |
| Payments | M-Pesa and one card route, subject to D-201 | More providers and countries | |
| Finance | Ledger, reconciliation, refunds, settlement tracking, exports | Event expenses, profitability, accounting links | |
| Admission | PWA scanner, manual codes, gates, overrides, authorized re-entry | Zones and session entitlements, certified hardware scanners | Offline mode, if approved |
| Communications | Transactional email | SMS, WhatsApp, reminders, campaigns | |
| Console | Tenants, people, plans, markets, feature flags, support cases, notices, payment exceptions, audit (widened by P005, D-151) | Timed access to a customer's workspace for support | |
| Partners | None | Sponsors, exhibitors, partner portal | |
| Reports | Dashboard basics, CSV export | Advanced analytics | Predictive |
| Language | English, with all text externalized | Swahili, other languages | Right-to-left |

Promotion codes are the closest call, because organizers often want early-bird prices. In the MVP, separate categories with sale windows cover that.

Hardware 2D scanners that act as a keyboard should work with the manual entry field from the first release. "Certified" means named models that have been tested and are supported.

## Earliest useful pilot

Free events need registration, passes and scanning, but no payment integration. Once Phases 08 and 10 are complete, a free-event pilot can prove the gate before real money flows. See the [sequencing recommendation](../07-development/DEVELOPMENT_ROADMAP.md#recommended-sequencing-adjustments).

## Exit criteria

The MVP is ready for commercial launch when the Phase 13 acceptance criteria are met, not when its features exist. See [UAT_ACCEPTANCE_CRITERIA](../08-quality-assurance/UAT_ACCEPTANCE_CRITERIA.md).
