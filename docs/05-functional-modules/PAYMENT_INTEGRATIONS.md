# Payment integrations (M10)

**Status:** Detailed draft. Provider independence and backend verification are Approved (P001 §10). Provider choice and funds flow are open (D-201). Phase 09.

## Before any build

Phase 09 cannot start until the funds-flow model is decided, at least one provider has agreed commercially, and sandbox access exists. Approval by a provider can take time, so begin these during earlier phases (DEP-004, DEP-005).

## Shape asked in P010

Development Prompt 010 asks for one payment orchestration engine that every channel passes through: mobile money (M-Pesa first, in Kenya), cards, banks, digital wallets, authorized cash and country gateways. The engine verifies, routes, keeps attempts idempotent and reconciles, and only a verified payment reaches order confirmation, ticket issuance, the receipt and the ledger. Anything it cannot confirm becomes a payment exception. Each provider declares what it can do; nothing assumes every provider does everything.

| Collection model | Who holds the money | Status |
|---|---|---|
| A. Organizer direct collection | The organizer's own merchant account; Tick'Events records, reconciles and charges its fee | Default (D-295) |
| B. Licensed marketplace or split payment | A licensed provider splits organizer proceeds, platform charges and processing charges | Only with an approved provider (D-201) |
| C. Managed event settlement | A licensed partner holds proceeds and pays out, possibly after the event | Only with legal and commercial approval (D-201); never an ordinary SyncScore account |

Section map, open points and the concept images are in the [prompt register](../10-project-governance/PROMPT_REGISTER.md#p010-section-map).

## Payment lifecycle

```text
created → pending → succeeded
              ├──→ failed | cancelled | expired
              └──→ needs_review → succeeded | failed, by authorized staff with approval
```

| Transition | Allowed evidence |
|---|---|
| To succeeded | A verified callback or direct provider query matching amount, currency and reference |
| To failed, cancelled, expired | Provider result, or timeout followed by a provider query |
| To needs_review | Any mismatch, unknown reference or late success |

A browser returning to the success page changes nothing. It only shows the current state.

## Providers

**M-Pesa.** The expected route is Safaricom's developer platform, with a payment prompt sent to the buyer's phone. Check these points against current official documentation and the signed agreement before design:

- How callbacks are authenticated. If they are not signed, confirm each success with a status query.
- Whether only whole shillings are accepted. If so, totals must be rounded by rule, not by accident.
- Buyers may pay late, pay twice, or cancel the prompt.
- Reversal and refund permissions, limits and timing.
- Which business account type fits the chosen funds flow.

**Cards.** Use the provider's hosted page or hosted fields, so that card numbers never touch Tick'Events servers. This keeps the card security burden low, though some obligations remain (C-06). Support strong customer authentication. Plan for chargebacks, which can arrive months later.

## Exceptions

| Exception | Handling |
|---|---|
| Amount differs | Hold for review; issue no tickets |
| Paid twice | Keep one; refund the other through approval |
| Paid after the hold expired | D-218 |
| Provider says paid, no local record | Create an exception; never discard |
| Local pending, provider unknown | Query on a schedule, then expire |
| Chargeback | Record it, notify the organizer, void an unused ticket by policy |

Exceptions have an owner, age, reason and resolution, and appear in both the organizer workspace and the console with suitable detail.

## Security

Callbacks follow [INTEGRATION_ARCHITECTURE](../04-architecture/INTEGRATION_ARCHITECTURE.md#incoming-callbacks). Never log full phone numbers, card data or credentials. Changes to payout details need multi-factor confirmation, a second approver, a notice to all owners and a waiting period (Proposed).

## Acceptance criteria

- **PAY-1** Visiting the success address without paying issues nothing.
- **PAY-2** A forged callback is rejected and raises an alert.
- **PAY-3** The same callback delivered ten times, including at the same moment, has one financial effect.
- **PAY-4** A callback with a changed amount goes to review.
- **PAY-5** A missed callback is recovered by query without staff action.
- **PAY-6** Adding a test provider requires no change to ordering or ledger code.
- **PAY-7** Sandbox credentials cannot be used in production, or the reverse.
