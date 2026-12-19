# Data privacy

**Status:** Privacy requirements are Approved in principle (P001 §10, §12). This is a design draft, not legal advice. Legal positions are tracked in [COMPLIANCE_REGISTER](COMPLIANCE_REGISTER.md).

## Who is responsible

Working position, to be confirmed by counsel (D-205):

| Data | Likely controller | SyncScore's likely role |
|---|---|---|
| Attendee registrations for an event | Organizer | Processor |
| Platform accounts and security logs | SyncScore | Controller |
| Marketplace browsing and recommendations | SyncScore | Controller |

This decides contracts, notices, and who answers a request from an individual.

## Data handled

| Data | Why | Default on pass | Sensitivity |
|---|---|---|---|
| Name | Identify the attendee | Shown | Normal |
| Email | Deliver the pass | Hidden | Normal |
| Mobile number | Signing in to an event, payment prompt, contact | Masked | Normal; reassigned between people over time |
| Nationality | Only if the organizer has a lawful need | Off | Treat with extra care |
| Custom answers | Organizer's purpose | Hidden | May be sensitive: health, religion, children |
| Payment reference | Reconciliation | Hidden | Restricted |
| Admission times | Entry control | Hidden | Shows a person's movements |
| Device and sign-in data | Security | n/a | Restricted |

Attendance itself can reveal sensitive facts, for example at a religious, political or medical event.

## Principles in the product

1. **Collect less.** Nationality and similar fields are off until the organizer adds them and states a purpose.
2. **Warn on sensitive questions.** The form builder flags health, religion, identity numbers and children's data.
3. **No personal data in QR codes, links or logs.**
4. **Separate consent.** Marketing consent is optional, unticked and recorded with its wording.
5. **Group buyers** give other people's data, so each assignee receives a notice.
6. **Organizer isolation.** One organizer never learns about a person's other events. A workspace also never sees its members' devices, sessions or failed sign-ins; those who look after its security see only whether a member has two-step sign-in (D-171, D-172).
7. **Temporary attendee identities.** Attendees prove a mobile number per event and keep no account. Their identity is deleted when no event needs it, and business records never depend on it. What is deleted when is in [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md#what-is-deleted-and-when-d-242-p006-36-to-39) (P006, D-242).

## Retention (Proposed, D-215)

| Data | Suggested period | Reason |
|---|---|---|
| Abandoned checkout details | 30 days | No continuing need |
| Attendee answers | 12 months after the event | Disputes and reporting |
| Orders, payments, ledger | As tax and accounting law requires | Legal duty; period to be confirmed |
| Admission records | 12 months, then aggregated | Disputes |
| Sign-in and security logs | 12 months | Investigation |
| Raw provider callbacks | 90 days | Reconciliation |
| Invitations that nobody accepted, and the name and address of former members | 12 months after they ended (GAP-047) | A workspace can tell who had access |
| Attendee codes, sessions, event access and identities | Until the event completes, then days (D-242) | Sign-in only; see [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md#what-is-deleted-and-when-d-242-p006-36-to-39) |

## Requests from individuals

The platform supports access, correction, export and deletion. Deletion replaces personal fields and keeps financial records that the law requires. Backups expire on their schedule, and a restored backup must have deletions applied again. Verify identity before acting.

## Transfers outside Kenya

The approved host has no African region, so personal data will be stored abroad. According to published summaries, Kenyan guidance from September 2026 treats hosting on foreign cloud servers as a cross-border transfer and expects notification to the regulator. Counsel must confirm what is needed (C-02, D-203).

## Before launch

Data map, impact assessment, privacy notices, processor agreements, list of sub-processors, regulator registration, breach procedure.
