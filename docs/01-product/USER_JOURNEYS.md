# User journeys

**Status:** Proposed flows built from approved requirements. Open rules point to the [decision log](../10-project-governance/DECISION_LOG.md).

## J1. Organizer: sign-up to published event

1. Registers and verifies their email address.
2. Creates a workspace: type, country, default currency and timezone.
3. Adds a logo and brand colours, or keeps the defaults.
4. Starts a Quick Event. Each step saves automatically.
5. Adds ticket categories with any name, price and quantity.
6. For a paid event, connects a payment method. Free events skip this.
7. Previews the event page, registration form and pass.
8. Publishes, and receives a stable registration link and a downloadable QR code.

**Exceptions:** a paid event cannot publish without a working payment method; publishing lists every missing item at once; tenant verification may be required before paid sales (D-201).

## J2. Buyer: event page to pass

1. Opens the event link or scans the registration QR.
2. Chooses tickets. The total, including any fee, is shown before payment.
3. Enters buyer details, then attendee details for each ticket, or chooses to assign them later.
4. Tickets are held for a limited time.
5. Pays. The page shows "waiting for confirmation" until the backend has verified the payment.
6. Receives confirmation and one pass per ticket.

**Exceptions**

- The hold expires, or payment fails or is cancelled: the buyer can try again if tickets remain.
- Payment is confirmed after the hold expired: rule needed (D-218).
- The buyer closes the browser: verification continues on the server and the pass is still delivered.
- The provider callback never arrives: the platform queries the provider.

## J3. Group buyer

James buys five tickets in one order with one payment and assigns them to five people. Each attendee gets an independent pass and QR code. Refunding one ticket does not affect the other four.

## J4. Attendee: arrival and entry

1. Opens the pass from a message or the portal.
2. Shows the QR code. If it will not scan, the agent enters the manual admission code.
3. The agent sees the result, then admits the attendee or sends them to a supervisor.

## J5. Gate agent: a shift

1. Signs in on an authorized device and is limited to assigned events and gates.
2. Scans continuously; the camera stays open between results.
3. Gets a result with an icon, text, colour and sound, plus vibration where the device supports it.
4. Refers exceptions to a supervisor.

All scan results and their actions are in [ACCESS_CONTROL](../05-functional-modules/ACCESS_CONTROL.md#scan-results).

## J6. Refund

1. The buyer requests a refund, or the organizer raises one.
2. An authorized user reviews it against the event's refund policy.
3. Above a threshold, a second person approves (D-207).
4. The ticket stops being valid for admission when the refund is approved, before the provider completes it (Proposed).
5. The provider confirms. The ledger and reconciliation update.

## J7. Finance officer: closing an event

1. Compares platform records with the provider statement.
2. Resolves each exception with a reason.
3. Sees gross sales, refunds, provider fees, platform fees, taxes and net proceeds.
4. Exports the report. Closed periods are corrected by new entries, never edits.

## J8. SyncScore administrator: helping a tenant

1. Finds the tenant and sees its operational status, not its attendee data.
2. If tenant data is needed, requests time-limited access with a reason.
3. Access is logged and visible to the tenant (Proposed, D-217).
