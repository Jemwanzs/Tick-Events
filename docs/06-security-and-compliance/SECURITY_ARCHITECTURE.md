# Security architecture

**Status:** Required control areas are Approved (P001 §12). Specific choices are Proposed. The Phase 01 baseline exists (security headers, limits, an unprivileged database login, supply-chain checks), and tenant isolation in the database since P03-M1, and accounts and sessions since P03-M4. Two-step sign-in and permissions follow in [PHASE_03_PLAN](../07-development/PHASE_03_PLAN.md). Threats are in [THREAT_MODEL](THREAT_MODEL.md); tests are in [SECURITY_TEST_PLAN](../08-quality-assurance/SECURITY_TEST_PLAN.md).

## Identity

| Control | Choice | Phase |
|---|---|---|
| Passwords | Argon2id, tuned on the host. Minimum 12 characters, checked against known breached passwords, no forced periodic change | P03 |
| Multi-factor | Authenticator app first, passkeys next. Mandatory for platform staff; strongly encouraged for owners and finance roles. SMS is not the only factor for privileged users | P03 |
| Sessions | Random identifier in a `Secure`, `HttpOnly`, `SameSite` cookie; only a hash is stored; idle and absolute limits; new identifier after sign-in or privilege change (D-111) | P03 |
| Recovery | Single-use, short-lived links; all sessions ended after reset; same response whether or not the account exists | P03 |
| Re-confirmation | Required for payout details, roles, exports and multi-factor changes | P03 onwards |
| Activity | Users see devices and sign-ins, and can end sessions | P03 |

Server-side sessions are preferred over self-contained tokens because access can be withdrawn at once, for example for a dismissed gate agent.

### How accounts work (P03-M4)

The `accounts` crate holds the rules; `http/accounts.rs` holds the endpoints.

| Rule | Reason |
|---|---|
| Register, sign-in, recovery and link requests answer the same with and without an account, and take at least half a second | Nobody can find out who has an account, from the text or the time |
| An unconfirmed address gets the answer of a wrong password | Otherwise registering an address and then signing in would tell |
| Confirming an address needs the link **and** the chosen password | Otherwise a stranger could register your address, wait for you to open the link, and use the account with their password |
| Registering an unconfirmed address again replaces its name and password | The first registrant never showed that the address is theirs |
| Recovery sets the password, confirms the address, ends every session and tells the owner. It does not sign in | A second step still applies afterwards |
| Links hold 32 random bytes after `#`, work once, and last 24 hours (confirm) or 1 hour (recover) | Browsers never send that part to a server. The value is made when the email is sent, so no queue holds it |
| A session starts only if the password just checked is still the password | A sign-in that overlaps a recovery cannot leave a session behind |
| The cookie is `__Host-tickevents-session`: `Secure`, `HttpOnly`, `SameSite=Strict`, this host only | Development has no HTTPS, so there it has a plain name and no `Secure` |
| Every change must come from a page at `WEB_ORIGIN` | Stops forged requests from other sites. Provider callbacks will need their own check |

**Passwords** are 12 to 128 characters and hashed with Argon2id (19 MiB, two passes). They are refused if they are the person's own address or one of 72,540 common breached passwords. That list comes from [SecLists](https://github.com/danielmiessler/SecLists) (MIT), holds fingerprints only and ships with the server (`scripts/breached-passwords.mjs`). Measure the hashing on the host and raise it before launch.

**The database** lets a transaction without a signed-in person see one row: the account with the address it was given, or the session or link with the hash it was given. Password hashes live in their own table.

**Not recorded:** failed sign-ins are counted for the limits, but not added to the account's history.

## Authorization

Backend only, deny by default, checked against membership, permission and resource on every request. See [ROLES_AND_PERMISSIONS](ROLES_AND_PERMISSIONS.md) and [MULTI_TENANCY](../04-architecture/MULTI_TENANCY.md).

## Application protection

- Validate type, length and range of all input. Reject unknown fields.
- Use parameterized SQL only. Build no SQL from user text.
- Rely on React's output escaping. Clean any organizer rich text in the backend with an allow-list.
- Set a strict content security policy, frame protection, `nosniff`, a referrer policy and HSTS. No inline script or style, except two fixed React Aria stylesheets allowed by hash (D-121, approved).
- Protect cookie-authenticated changes against cross-site request forgery.
- Allow only known origins for cross-origin requests.
- Never fetch a user-supplied address from the server without an allow-list and blocking of internal networks.
- Show generic errors to users; keep details in protected logs.

## File uploads

Check real content, not only the extension. Limit type, size and image dimensions. Re-encode images and remove metadata. Rename files. Store them privately and serve from a separate domain. Do not accept SVG from organizers until a safe cleaning process is proven. Scan other documents for malware if they are ever accepted.

## Rate limits and abuse

Limit by account, address, device and tenant as suitable. Strictest on sign-in, recovery, one-time codes, manual admission codes, checkout and public search. Many people in Kenya may share one mobile network address, so address alone must not block buyers.

The `limits` crate offers two rules, counted in PostgreSQL so that every running copy shares them (P03-M2):

- **Quota:** so many uses in a period, for ordinary traffic.
- **Backoff:** a few free attempts, then delays that double up to a longest one, for guessing passwords and codes. Attempts made during a delay are refused and do not lengthen it, so nobody is locked out for good.

An attempt counts before its outcome is known, so parallel requests cannot pass together. Addresses and accounts are stored only as keyed hashes. The worker removes expired counts every hour. The key is `LIMITS_KEY`, and the visitor's address comes from where `CLIENT_ADDRESS` says. An IPv6 block (/64) counts as one address.

| What | Counted for | Limit (D-134) |
|---|---|---|
| Sign-in | One address at one account | 5 free, then waits from 30 seconds to 15 minutes |
| Sign-in | One account, from anywhere | 20 free, then waits from 1 second to 1 minute |
| Sign-in | One address | 300 in 10 minutes |
| Registering, or asking for a link | One account, each kind apart | 5 an hour |
| Registering, or asking for a link | One address | 100 an hour |
| Opening a link | One address | 300 an hour |
| The password asked for with a link | One account | As the first row |
| Creating a workspace | One person | 10 a day |

The waits that a stranger can cause for someone else are short on purpose. A constant attack can still make the owner wait up to a minute at a time; recovery by email stays open and clears the wait. A refusal is a 429 with `Retry-After`, the same with and without an account.

## Data protection

- TLS for all external traffic. Database traffic stays on the private network.
- Confirm the host's encryption of stored data in writing (GAP-016).
- Provider credentials and multi-factor secrets are also encrypted by the application, with a key outside the database and a rotation procedure.
- Data handling rules are in [DATA_PRIVACY](DATA_PRIVACY.md).

## Secrets

Held in the host's environment settings, different for each environment, and never in the repository, images, logs or frontend bundles. Anything in a `VITE_` variable is public. Rotate when someone leaves, on exposure, and on a schedule.

## Audit trail

Records actor, tenant, action, target, time, source, reason and changed values, without secrets. Append-only for the application: it can add and read, not change or remove. The database sets the time and ties the actor to the signed-in person, so neither can be forged by our code. A record is saved in the same transaction as its change, or not at all. Workspace events and personal account events are separate tables. The request ID links a record to the logs; network addresses are not stored here. (`audit` crate, P03-M2.) No record is ever removed until a retention period is approved (D-215). Required for sign-in events, roles, publishing, prices, orders changed by staff, refunds, payouts, overrides, exports, code reveals, platform staff access and configuration.

## Email and jobs

Addresses and messages have types that cannot be printed, jobs hold references only, and errors are reduced to fixed codes. A test captures every log line at the most detailed level while a message is sent and while one fails, and finds no address. Another walks through registration and sign-in, and finds no password, link, session value, name or network address. The provider's key is never printed, and its connection refuses plain HTTP. (P03-M3)

## Supply chain

Lockfiles committed; automated vulnerability and licence checks; secret scanning; CI actions pinned to exact commits with least permissions; small non-root containers.

## Administration

Named accounts only. No shared logins. Production database access is exceptional, time-limited and logged. Console access is separate and requires multi-factor authentication.

## Acceptance criteria

| ID | Criterion | Verification | Phase |
|---|---|---|---|
| S-1 | Every tenant endpoint passes cross-tenant tests | Automated | P03 on |
| S-2 | Every route declares its permission or is marked public | Automated route listing | P03 on |
| S-3 | No secret in the repository history | Scanner in CI | P01 |
| S-4 | No known critical or high vulnerability without a recorded exception | Scanner in CI | P01 |
| S-5 | Revoked sessions fail on the next request | Automated | P03 |
| S-6 | Audit records cannot be changed by the application role | Database test | P03 |
| S-7 | Security headers are present | Automated | P01 |
| S-8 | Dangerous uploads are rejected | Automated | P05 |
| S-9 | Logs contain no secrets or attendee data | Automated patterns and review | P03 on |
| S-10 | Independent penetration test has no unresolved critical or high finding | External | P13 |
