# Ticketing engine

**Status:** Detailed draft. Requirements from P001 §10 are Approved; mechanisms are Proposed. Phase 08. Development Prompt 009 (2026-12-24) extends this module; the proposed [Phase 08 plan](../07-development/PHASE_08_PLAN.md) holds its full design, and the changes it proposes here are marked with their decisions (D-270 to D-286).

## Ticket categories

Organizers define every category. Regular, VIP and VVIP may appear as suggestions in a template, but the code has no special cases for them.

| Attribute | Notes |
|---|---|
| Name, description, benefits | Free text, translatable later |
| Price and currency | Zero means free. Currency follows the event |
| Quantity | Optional event-wide capacity also applies |
| Availability period | Start and end in the event's timezone |
| Limits | Minimum and maximum per order |
| Visual identifier | Colour plus icon or label, never colour alone |
| Visibility | Public, hidden, or by link |
| Admission rules | Valid dates, gates, re-entry |

Sold categories cannot be deleted. Price changes affect only new orders. Capacity cannot fall below tickets held and sold.

## Order flow

1. **Select.** The backend calculates the price. Client totals are ignored.
2. **Hold.** Stock is reserved for a limited time. Proposed default: 15 minutes (D-218); P009 §28 proposes 10 minutes, set per event within a platform maximum (D-272).
3. **Details.** Buyer and attendee information is checked against the form version.
4. **Confirm.** Free orders confirm at once. Paid orders wait for verified payment.
5. **Issue.** Tickets activate in the same transaction that confirms the order. Pass rendering and messages run as jobs.

Two situations need a rule (D-218):

- **Payment confirmed after the hold expired.** Proposed: issue if stock remains; otherwise refund automatically and tell the buyer. P009 §29 proposes instead: never issue by itself; reallocate in one transaction where stock and policy allow, otherwise a financial exception for refund (D-272).
- **Payment in progress when the hold is about to end.** Proposed: extend the hold until the provider's own timeout.

## Order item record

Category name, unit price, discount, fees, tax and currency are copied onto the order when it is placed. Later changes to the category do not affect it.

## Admission credentials

Each ticket has one credential record that can be presented in two forms. Both resolve to the same ticket and entitlements, so using one uses the other (P009 §52, D-273).

| | QR credential | Manual code |
|---|---|---|
| Use | Scanned | Typed by an agent |
| Form | Random, at least 128 bits | Short, from an alphabet without look-alike characters |
| Protection | Cannot be guessed | Valid only for one event; attempts are limited per device and agent |
| Storage | Not readable as plain text in the database | Same |
| Shown | On the pass | Hidden until revealed |

**What the QR contains:** a version marker and the credential. No name, phone number, category, price or ticket number.

Open design choice (D-114), to be settled in an ADR before P08:

| Option | Benefit | Cost |
|---|---|---|
| Random value, stored encrypted with a hash for lookup | Simple; nothing to derive | Encryption key management |
| Value derived from the ticket and a server key | Nothing secret stored per ticket | Losing the key exposes all tickets; rotation is harder |
| Digitally signed value | A device can check authenticity offline | Larger QR code; does **not** detect duplicates offline |

**Recommendation:** the first option for the MVP. The version marker allows a signed format later.

Reissuing a pass cancels the old credential. A visible ticket number, such as TKT-0001 in the mockups, is only a reference and can never admit anyone.

## Pass

- Default layout uses CR80 proportions, 85.60 × 53.98 mm, with the QR code on the left and details on the right.
- Organizers choose which fields appear, within privacy limits.
- A print version must keep the QR code readable at actual size. Test with real printers and scanners.
- On narrow screens, the same information is stacked. A CR80 card at 320px would be too small to read or scan.

## Invariants

- **TKT-1** held + sold never exceeds capacity.
- **TKT-2** A confirmed paid order has a verified payment for its full amount.
- **TKT-3** A ticket belongs to exactly one order item.
- **TKT-4** Only active tickets have a usable credential.
- **TKT-5** Confirming an order twice issues tickets once.
- **TKT-6** The same QR credential is never issued twice.

## Key tests

200 buyers compete for the last 10 tickets and exactly 10 succeed; a hold expires during payment; a callback arrives twice; one ticket in a group order is refunded; a category is edited between selection and payment; a printed pass scans under poor light.
