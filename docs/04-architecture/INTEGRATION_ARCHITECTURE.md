# Integration architecture

**Status:** Provider-independent payments are Approved (P001 §10). Patterns are Proposed. No provider has been chosen or contacted.

## Pattern

Each kind of integration has an interface owned by Tick'Events and one adapter per provider. Business modules use the interface. Provider names, fields and codes stay inside the adapter.

| Kind | Interface covers | First providers to evaluate | Phase |
|---|---|---|---|
| Payments | Start, query, verify callback, refund, fetch statement | M-Pesa; a licensed card provider | P09 |
| Email | Send, delivery status, bounces | To be evaluated (D-216) | P03 |
| SMS, WhatsApp | Send, status, opt-out | To be evaluated (D-216) | P11 |
| File storage | Put, signed link, delete | S3-compatible storage | P05 |
| Maps and addresses | Look up, display | To be evaluated | P06 |
| Calendar | Event file download | Standard `.ics`; no provider needed | P08 |

Provider capabilities differ. The interface exposes a capability list, such as "supports partial refund", so screens offer only what works.

## Outgoing calls

Timeouts on every call; limited retries with increasing, varied delays and only where safe; idempotency references sent where supported; a circuit breaker for repeated failure. Never hold a database transaction open during a network call.

## Incoming callbacks

1. Receive over HTTPS at a provider-specific path, with a size limit.
2. Verify it by the strongest method available: signature, then shared secret. Network allow-listing is an additional layer, not proof.
3. Store the raw message with restricted access and limited retention.
4. Deduplicate by provider event or transaction ID.
5. Respond quickly and process in the background.
6. Match the amount, currency and reference to the expected payment.
7. Where callbacks are not strongly signed, confirm with a direct status query before marking success.
8. Send anything that does not match to payment exceptions.

Callbacks arrive late, twice, out of order, or never. A scheduled query covers missing ones.

## Credentials

Organizer provider credentials are encrypted before storage, with a key kept outside the database. They can be replaced but never displayed again, are excluded from logs, and their use is audited. Sandbox and live credentials are separate and visibly labelled.

## Adding a provider

Requires a commercial agreement, security and licence review, sandbox tests, the shared adapter test suite, reconciliation support, an outage plan, and a decision log entry.
