# Attendee identity

**Status:** Proposed with the [Phase 05 plan](../07-development/PHASE_05_PLAN.md) (2026-12-18). Nothing here is built. Source: P006 §4, §24 to §47 ([full text](../10-project-governance/prompts/P006.md)). Decisions D-158 to D-161, D-166, D-239, D-240 and D-242 are open. Retention periods are proposals until counsel reviews them (GAP-046). P007 (§19, §42 to §45, §64) agrees with this contract and changes nothing in it; the [Phase 06 plan](../07-development/PHASE_06_PLAN.md#attendee-identity-d-158-p007-19-42-to-45-64) builds it.

This document is the single source for how attendees prove who they are. The [attendee portal](ATTENDEE_PORTAL.md), registration and ticketing ([TICKETING_ENGINE](TICKETING_ENGINE.md)), admission and payments use it and add no sign-in of their own (P006 §45, §49).

## Two kinds of identity

| | Persistent identity | Temporary attendee identity |
|---|---|---|
| Who | Organizer owners and teams, platform staff | Ordinary attendees |
| Proven by | Email, password, optional second step (P03) | A one-time code sent to a mobile number |
| Holds | Names, address, preferences, sessions, devices | A keyed hash of the number and the number encrypted. Nothing else |
| Scope | Workspaces by membership; the console by staff role | One event at a time, through event access |
| Lifetime | Until the person closes the account | Until no event needs it |
| Table | `users` | `attendee_identities` |

The two never merge. A person who owns a workspace and also attends an event has one of each, and an attendee session can never open a workspace, the console or another event (P006 §4, §31, §55).

## Journey (P006 §25, §51)

1. The attendee opens an event's registration link, its public QR code, an invitation or the event page. The event is known from the link.
2. They enter a mobile number. The country list contains the event's market first and every other country after it; nothing defaults to Kenya.
3. The backend parses the number (D-160). An invalid number gets an error; a valid one always gets the same answer, "If this number can receive messages, a code is on its way", whether or not it has been seen before.
4. They enter the code. The input accepts autofill (`autocomplete="one-time-code"`) and a numeric keyboard.
5. The backend checks it, finds or creates the identity, finds or creates the access for this event, and starts a session for this event.

Nobody chooses between "sign up" and "sign in". A returning attendee goes through the same two screens and finds their access as they left it (P006 §32).

## Phone numbers (D-160, P006 §26)

- Stored as E.164 after parsing with the country chosen. Spaces, brackets, a leading 0 or the international prefix all give the same number.
- The backend decides validity with full metadata; length alone never does.
- The lookup key is HMAC-SHA-256 over the E.164 form with a key outside the database, so a copy of the table does not list numbers. The number itself is encrypted with `ENCRYPTION_KEYS` (P03-M6), for sending codes.
- Logs and audit records never hold a number. Screens show it masked (`+254 7•• ••• 678`).

## One-time codes (D-161, P006 §27, §52)

A challenge belongs to one number, one purpose (`event_access`, and later others such as an organizer's own number) and one scope (the event). The proposed figures are platform settings, not constants:

| Rule | Proposed |
|---|---|
| Code | 6 digits from the operating system's random source |
| Stored | Keyed hash with the challenge id; never the code |
| Lifetime | 10 minutes |
| Wrong attempts per challenge | 5, then the challenge is void |
| Asking again for the same number and event | After 60 seconds; a new code voids the old one |
| Codes per number | 5 an hour, 10 a day, across all events |
| Codes per network address | Generous, because many people share mobile networks (SECURITY_ARCHITECTURE) |
| Codes per event | A ceiling set by the event's expected size, to notice pumping |
| Platform budget | A daily total of messages; beyond it requests wait and staff are alerted |
| Countries | Only countries open in the market list can receive codes |

The answer never says whether the number is known, registered elsewhere or limited for another event. A limit on one event never blocks another event's code more than the per-number limit does (P006 §52). Development writes codes to `.local/sms`, labelled as such; production refuses that transport, and no answer ever contains a code (P006 §27).

## Event access and sessions (P006 §28 to §31)

Built with events, in P06 (D-158).

- `event_attendee_access`: tenant, event, identity, state (`active`, `revoked`), verified at, last verified at, revoked at. Unique on event and identity, so the same number has one access per event and any number of events (P006 §30).
- No uniqueness anywhere ties a number to one event, one ticket or one booking. Limits per event, per booking or per number are the registration engine's rules, inside one event (P006 §30, §34).
- `attendee_sessions`: one per identity and event, a random cookie value stored as a hash, the same lifetimes as other sessions unless the event ends first. A browser may hold sessions for several events at once. The cookie design is settled in the P05-M1 ADR.
- Every attendee request checks the session, the access state and the event's state, in the backend. Organizers see their own event's registrations (P08); they never see access rows, identities or sessions of other events, and nobody can search by number across the platform (P006 §47).

## Booking contacts and tickets (P006 §34, §46)

The verified number is the **booking contact**. The purchaser, each attendee and each ticket holder are separate records of P08. One contact may hold several tickets when the event allows it. Each ticket has its own credential; the admission QR never contains or derives from the number. The public registration QR only opens the event's page and proves nothing (D-008).

## Event states and access (D-239, P006 §40)

| Event state | New attendees | Existing access | Cleanup |
|---|---|---|---|
| Published, registration open | Yes | Kept | – |
| Registration closed | No | Kept | – |
| Postponed or rescheduled | As the organizer decides | Kept; tickets stay valid unless refunded | – |
| Suspended | No | Kept, read only | – |
| Cancelled | No | Kept for refunds and support | When refunds and support cases are settled, or after the support period |
| Completed | No | Revoked at once | Starts at once |
| Archived | No | Already revoked | Already done |

Reopening a completed event (P006 §44) needs the event permission, a reason and the record of who did it. Deleted identities are not recreated: attendees prove their number again, and their tickets, which never depended on the identity, stay valid.

## Completion contract with P06 (P006 §35, §42, §45)

What P06 must provide, and what this service does with it:

1. The Event Book moves an event to Completed in one transaction that checks the organizer's permission and the event's state, records the time, closes registration and adds a job `event.completed` with the event id. The job is unique per event, so a second completion or a retry adds nothing.
2. The job, in one transaction: marks every access of the event revoked, deletes its sessions and its open code challenges, and records counts.
3. For each identity that had access, in its own transaction: lock the identity row; if it still has active access to another event, or a retention hold (D-242), keep it; otherwise delete it. A new access being created at the same moment holds a key lock on the identity through its foreign key, so the delete waits for it and then sees it, or the new access fails and the attendee simply proves their number again for a fresh identity (P006 §42).
4. Revoked access rows are deleted after the period of D-242.
5. The job records its state: pending, running, completed, partly completed (some identities held), deferred, failed. A failed job retries; running it again changes nothing that is already done. Staff can retry it from the console.

The organizer's summary and the console's totals show counts only: access revoked, sessions ended, identities deleted, identities kept and why, exceptions. No number, name or identity id (P006 §43).

## What is deleted, and when (D-242, P006 §36 to §39)

Proposed. Counsel confirms the periods before real data (GAP-046). "Business records" are those of P08 to P10, each holding its own minimal copy of the contact details it needs, never a reference to the identity (D-166).

| Data | Purpose | Kept until | Then |
|---|---|---|---|
| Code challenge | Proving a number | Used, void or expired, plus one day for abuse checks | Deleted |
| Attendee session | Staying signed in to one event | Ends, expires or the event completes | Deleted |
| Event access | Reaching one event | Revoked, plus 30 days for support questions | Deleted |
| Attendee identity | Recognising the number for any event | No active access and no hold | Deleted |
| Limit counters | Stopping abuse | Their window ends | Deleted (P03-M2) |
| Registration answers | The organizer's event | The organizer's retention period, within legal limits | Deleted or anonymized (P08) |
| Orders, payments, refunds, tickets, admissions | Financial and legal evidence | Statutory periods (D-215) | Contact details removed; amounts and references kept |
| Audit and cleanup records | Proving what happened | D-215 | No numbers in them to begin with |

Holds that keep an identity or access: an open refund or chargeback, an open support case, a legal hold, a data subject request in progress. A plan or commercial setting can never extend these periods for marketing (P006 §39).

Hashed numbers in other records would still identify a person to anyone with the key, so they are not called anonymous (P006 §38).

## After the event (D-240, P006 §41)

Once access is revoked, the attendee does not sign in again to that event. Receipts, refund questions, disputes and certificates are reached through the personal link in the confirmation message for that order, together with a code to the number on the order, for a limited period. A number alone never opens past orders, because numbers are reassigned to new people.

## Tests

Listed now so that nothing is forgotten when events exist. Those marked P05 run in P05 against the code engine and identities; the rest run in P06 against real events (D-158).

| P006 | Scenarios | When |
|---|---|---|
| §55 | Valid, invalid and equivalent numbers; right, wrong, expired and reused codes; resend wait; attempt limits; identity created once; persistent and attendee identities kept apart | P05 |
| §55 | Returning attendee; one access per event; the same number in two, three, overlapping and different organizers' events; session of one event refused at another; attendee refused at a workspace | P06 |
| §56 | Every completion and cleanup case, including concurrency, retries, holds, cancellation, postponement and reuse of the number afterwards | P06 |
