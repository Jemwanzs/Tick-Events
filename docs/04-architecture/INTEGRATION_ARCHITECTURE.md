# Integration architecture

**Status:** Provider-independent payments are Approved (P001 §10). Patterns are Proposed. Email goes through Resend (D-029); no other provider has been chosen or contacted.

## Pattern

Each kind of integration has an interface owned by Tick'Events and one adapter per provider. Business modules use the interface. Provider names, fields and codes stay inside the adapter.

| Kind | Interface covers | First providers to evaluate | Phase |
|---|---|---|---|
| Payments | Start, query, verify callback, refund, fetch statement | M-Pesa; a licensed card provider | P09 |
| Email | Send. Delivery status and bounces later (GAP-035) | Resend (D-029) | P03 |
| SMS, WhatsApp | Send, status, opt-out | To be evaluated (D-216) | P11 |
| File storage | Put, signed link, delete | S3-compatible storage | P05 |
| Maps and addresses | Look up, display | To be evaluated | P06 |
| Calendar | Event file download | Standard `.ics`; no provider needed | P08 |

Provider capabilities differ. The interface exposes a capability list, such as "supports partial refund", so screens offer only what works.

## Outgoing calls

Timeouts on every call; limited retries with increasing, varied delays and only where safe; idempotency references sent where supported; a circuit breaker for repeated failure. Never hold a database transaction open during a network call.

## Email

The `email` crate has one `Mailer` with two ways to deliver, chosen by [settings](../09-infrastructure/ENVIRONMENT_STRATEGY.md#configuration):

- **Folder:** saves each message as a text file. Development only; other environments refuse to start with it.
- **Resend:** outside production it sends only to the addresses listed in `EMAIL_TEST_RECIPIENTS`.

Messages are plain text and leave through the [job queue](SYSTEM_ARCHITECTURE.md#background-work). The job's id is sent as the idempotency key. Resend ignores a repeat for 24 hours and our retries end after about three, so a retry does not deliver twice.

| Resend answers | We |
|---|---|
| Accepted, or "same key, different message" | Finish: one was sent |
| Key refused or domain not verified; quota used; busy; unreachable; slower than 20 seconds | Try again later |
| Anything else | Stop and keep the job visible |

Only our own short codes are stored and logged, because the provider's text can repeat an address.

**To send real email:** verify a domain with Resend (DEP-009), create a key limited to sending, set the variables, and run `tickevents email-check <address>`. Resend's free plan, seen 2026-12-17, allows 3,000 emails a month and 100 a day. Moving to a paid plan needs approval. Resend handles names and addresses, so it belongs in the privacy review (D-203, D-205).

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

## As built (P04-M4 part 2, D-296)

The platform's own integration registry is in the console. An entry names a provider, its category, its environment, and the markets and currencies it works in by its own account. It connects nothing: there is no adapter yet, so no entry is checked, and its status is only `available`, `configured` or `disabled`.

Credentials are sealed on arrival with AES-256-GCM under `ENCRYPTION_KEYS` (the first key seals; older keys still open what they sealed), bound to their own row, and stored in `integration_credentials`, which no list reads. The application login may write and erase a sealed value but has no grant to read one: the first adapter (P09) adds that read deliberately, for that adapter. New credentials are an `integration.credentials` request for a second person; replacing and revoking erase the old value, and a value whose request ends without being carried out is erased by a trigger. Answers, history, requests, logs and email name fields only.

Still to come with the adapters: verifying credentials, sandbox tests, production approval, health checks, operational and degraded states, and organizers' own credentials with `tenant_id` (P09).

## Adding a provider

Requires a commercial agreement, security and licence review, sandbox tests, the shared adapter test suite, reconciliation support, an outage plan, and a decision log entry.
