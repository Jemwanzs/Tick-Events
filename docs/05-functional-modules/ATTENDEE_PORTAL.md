# Attendee portal (X02)

**Status:** Outline. Details Proposed. Phase 08.

## Purpose

Lets buyers and attendees find tickets, open passes, assign tickets, correct details, request refunds and manage their data.

## Getting in

Attendees have no password and no permanent account (P006 §24). How they prove who they are is defined once, in [ATTENDEE_IDENTITY](ATTENDEE_IDENTITY.md); the portal adds nothing of its own. Proposed (D-240, replacing D-229):

- **During an event's life:** the mobile number and a one-time code, for that event only. Each event is separate: the portal never lists one person's tickets across events or organizers.
- **After completion:** the personal link in the order's confirmation message, plus a code to the number on the order, for a limited period. Personal links are unguessable, expire or can be revoked, and do not allow changes to payment or identity details by themselves.

Phone numbers are reassigned between people over time, so a phone number alone never unlocks past orders.

## Functions

| Function | MVP | Notes |
|---|---|---|
| View one's tickets for an event | Yes | For that event only (P006 §31, §47) |
| Open the pass | Yes | Works on weak connections after first load |
| Reveal the manual admission code | Yes | Hidden until tapped; see below |
| Assign a ticket to someone | Yes | The assignee gets their own pass |
| Correct attendee details | Yes | Until a cut-off set by the organizer |
| Request a refund | Yes | According to the event's policy |
| Add to calendar | Yes | Standard calendar file |
| Transfer a ticket | Later | New credential issued and the old one cancelled |
| Apple or Google Wallet pass | Later | Requires provider accounts |
| Download or delete my data | By P13 | See [DATA_PRIVACY](../06-security-and-compliance/DATA_PRIVACY.md) |

## Layout (P02-M10)

Phone first (P003 §15). Five destinations at most, so a phone shows them all in a bottom bar without a More menu; from tablets they sit in a tab row under the header. Destinations (D-127, approved): My tickets, History, Messages, Support, Profile. Event information, registration, ticket choice, checkout and confirmation are steps in a purchase, not menu destinations. Content keeps one readable column. The header carries the Tick'Events logo; organizer branding appears on each event and pass. Only a labelled preview exists; no tickets, orders or payments.

## The pass on screen

Event name, date, time with timezone, venue, attendee name, category, QR code and organizer branding. The mobile number is masked by default. Nationality appears only if the organizer lawfully collects it and chooses to show it.

- The QR code keeps a white background in dark mode, with enough quiet space to scan.
- The screen suggests raising brightness.
- A void ticket shows its state and no usable QR code. An old screenshot still fails at the gate, because the server decides.

## Manual admission code

Hidden by default. The holder reveals it after opening the pass through a verified route. Organizer staff need a separate permission, and each staff reveal is audited. See [TICKETING_ENGINE](TICKETING_ENGINE.md#admission-credentials).

## Acceptance criteria

- One attendee cannot open another's pass by changing an address.
- The assignee of a ticket cannot see the buyer's order total or other attendees.
- A voided ticket stops showing a usable pass on the next refresh.
- The pass page meets the responsive and accessibility criteria at 320px.
