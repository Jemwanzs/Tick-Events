# Security architecture

**Status:** Required control areas are Approved (P001 §12). Specific choices are Proposed. The Phase 01 baseline exists (security headers, limits, an unprivileged database login, supply-chain checks), and tenant isolation in the database since P03-M1, and accounts and sessions since P03-M4. Roles and permissions exist since P03-M5, and two-step sign-in since P03-M6. Threats are in [THREAT_MODEL](THREAT_MODEL.md); tests are in [SECURITY_TEST_PLAN](../08-quality-assurance/SECURITY_TEST_PLAN.md).

## Identity

| Control | Choice | Phase |
|---|---|---|
| Passwords | Argon2id, tuned on the host. Minimum 8 characters, because every account also has two-step sign-in before it uses a workspace (D-288); checked against known breached passwords; no forced periodic change | P03, P04 |
| Multi-factor | Authenticator app (P03) and passkeys (P04-X2). Required before anyone uses a workspace (D-288) and for platform staff. SMS is never the only factor for privileged users | P03, P04 |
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

**Passwords** are 8 to 128 characters and hashed with Argon2id (19 MiB, two passes). NIST SP 800-63B allows 8 only where a second step is always required, so every account turns on two-step sign-in before it creates, joins or opens a workspace (D-288). Passwords are refused if they are the person's own address or one of 999,341 breached passwords: the million most common of three SecLists files from 8 characters, and the long tail of ten million from 15, which keeps every entry of the earlier list (D-157, D-288). That list comes from [SecLists](https://github.com/danielmiessler/SecLists) (MIT), holds fingerprints only and ships with the server; `scripts/breached-passwords.mjs` names the files. Measure the hashing on the host and raise it before launch: a hash made with older settings is replaced when its owner next signs in.

**The database** lets a transaction without a signed-in person see one row: the account with the address it was given, or the session or link with the hash it was given. Password hashes live in their own table.

**Recorded:** since P03-M6, a wrong password or code is added to the account's history as well as counted for the limits.

### Two-step sign-in and confirming identity (P03-M6)

A person adds an authenticator app (RFC 6238: six digits, every 30 seconds) and gets ten recovery codes. `second_step.rs` in the `accounts` crate holds the rules.

| Rule | Reason |
|---|---|
| A session can start only with a value that the second step alone can make | No way in, now or later, can forget the step. An old link from an email stops there too |
| Signing in sends address, password and code together. Without a code the answer is `SECOND_STEP_NEEDED`, and only after the right password | Nothing half signed in is stored, and a stranger cannot find out who uses a second step |
| Each code works once, even in parallel requests, and never after a newer one. The codes just before and after now count as well | Clocks differ a little. A code seen over a shoulder is worthless |
| After 5 wrong codes, waits from 30 seconds to 15 minutes, for the account as a whole | About 100 guesses a day, of a million |
| Recovery codes have 80 random bits, work once, and are stored as hashes | Too many to try, even with a copy of the database |
| Turning it on ends every other session | They started without it |
| A new app is set up next to the one in use, which works until the new one gives a right code. Then other sessions end and there are new recovery codes (D-175) | Moving to a new phone never leaves the password alone in between |
| Recovery by email leaves the second step as it is | Reading someone's email is not enough |
| Each change, and each use of a recovery code, sends the owner one email | They notice what they did not do |

**The app's secret** is encrypted (AES-256-GCM) for its owner's row, so a copy of it in another row does not open. The key is in `ENCRYPTION_KEYS`, outside the database.

To replace the key: put the new one first, keep the old one after a comma, and restart the API. Each secret moves to the new key when its owner next uses a code. Remove the old key once `SELECT key_id, count(*) FROM user_factors GROUP BY key_id`, run by an administrator of the database, shows only the new one. If a key is lost, its owners need a recovery code, then set up their app again.

**Confirming identity.** Signing in, or giving the password (and code) again, counts for 15 minutes (D-156). Outside that time these answer `NOT_CONFIRMED`: turning two-step sign-in on or off, new recovery codes, creating, changing or assigning roles, inviting people, suspending, restoring or removing a member, and leaving a workspace. A permission says itself whether it needs this (`Permission::is_sensitive`), and `Workspaces::open` checks it after membership and the right, so that nobody is asked for a password only to be refused. Confirming gives the session a new cookie, so that a stolen copy of the old one is not trusted with it. Changing the password always takes the current one, and ends every other session and every recovery link.

**Invitations.** The link holds 32 random bytes after `#`, and the database holds only their hash. It works once, for 7 days, and only until it is withdrawn or sent again. It is not enough by itself: the person must be signed in with the invited address as their confirmed one. Their sender must still be an active member with the right to invite and to give every role offered; both are held still while someone joins. One answer, `LINK_NOT_VALID`, covers every reason a link fails. The email does not name the workspace (D-167).

**Ownership.** An owner offers, a member accepts, and both confirm who they are. Accepting checks again that the one who offered is still an active owner. Offering, accepting and leaving hold the workspace still, so two of them at once cannot leave it without an owner (D-169).

**Two-step sign-in in a workspace.** Every workspace requires it (D-288, replacing the per-workspace choice of D-171). Every request inside a workspace checks it, and so do creating one and accepting an invitation, so turning it off, for example to change phones, stops a member at once until it is on again. Without it an account manages only itself. A workspace can see whether a member has it, never the secret, its age or the recovery codes.

**Signing out a member.** The membership keeps the moment. A session that confirmed who the person is before that moment does not open the workspace until it confirms again (D-172). A copied session is therefore worth nothing there without the password.

**Members who are suspended or removed** are stopped at their next request, because membership is read again each time. Their own account and other workspaces are not affected.

**Someone who has lost both phone and recovery codes** cannot get in. Staff help them in P04, with a check of who they are.

### Passkeys (P04-X2)

A passkey is a key pair that the person's phone, computer or password manager keeps; the server holds only the public half. `passkey.rs` in the `accounts` crate holds the rules, and verification is done by `webauthn-rs` (MPL-2.0, D-041), never by our own cryptography.

| Rule | Reason |
|---|---|
| A passkey belongs to one site: the host name of `WEB_ORIGIN`. A passkey from another site, or a key the account never registered, is refused with `PASSKEY_REFUSED` | A look-alike site cannot use what was made for ours |
| The device must check that it is its owner (fingerprint, face or PIN) every time | A passkey then counts as both steps of sign-in, like password and code together (D-289, D-197) |
| Each sign-in, addition or confirmation starts with a random challenge that works once, for 5 minutes, for the purpose it was made for, and for the same session. Only its hash is stored, and it is deleted when it is used, even when the answer fails | A copied answer cannot be replayed |
| A counter that goes backwards refuses the key and records it | It suggests a cloned key |
| Adding or removing a passkey needs a confirmed identity, records it, and sends the owner one email. At most 10 per account | Someone at an open computer cannot add their own key |
| A passkey can also confirm identity, in place of the password and code | The person can step up without typing secrets |
| Starting a sign-in counts like a sign-in from that address; wrong answers wait as in the limits table below | Attempts are limited without telling a stranger which accounts exist |

A passkey does not replace the authenticator app: workspaces still need two-step sign-in (D-288). Passkeys need a domain name: browsers do not allow them on an IP address, so local development uses `localhost`. Changing the production domain leaves existing passkeys behind; people then sign in with password and code and add new ones.

### Platform staff (P03-M10)

The `staff` crate holds the rules. `Staff::open` is the only way in.

| Rule | Where it holds |
|---|---|
| A staff account belongs to no workspace and never did (D-140) | Foreign keys: `memberships` can only point at an account that is not staff, `staff_roles` only at one that is |
| Staff always have two-step sign-in and a confirmed address | A constraint on `users`. Turning the second step off is refused, past the API too |
| The running application makes someone staff in one way only: the person accepts an invitation (D-191, D-192) | A trigger on `users` refuses `is_staff` unless the invitation of the link the transaction holds was accepted by that person, and never sets it back. `staff_roles` takes only the roles that invitation offers, while the link is in hand; accepting removes the link, so it cannot be repeated. The login cannot change or delete roles |
| Staff routes answer 404 to everyone else | `StaffTx` reads the roles again in the transaction that does the work, so a lost role or a suspension ends access with the next request |
| Staff reach no customer's data | `StaffTx` opens no workspace. The database shows staff only staff roles and suspensions, the platform's history and the names of fellow staff |
| Sessions end after 30 minutes unused, 12 hours at most, and with the browser (D-130, D-173) | `session.rs` in the `accounts` crate |

**The first platform owner (D-174).** There is no default account and no password to hand over.

1. Register an address that is used for nothing else here, confirm it, and turn on two-step sign-in. Keep the recovery codes apart from the phone (GAP-048).
2. On the server, with `APP_ENV` and `MIGRATION_DATABASE_URL` set, run `tickevents appoint-platform-owner <address>`. Locally: `npm run staff:owner -- <address>`.
3. Sign in again. The account was signed out everywhere, and got an email. Its own history and the platform's both show the appointment.

The command refuses an account that is unknown, disabled, unconfirmed, without a second step, or in a workspace, and it refuses everyone once there is a platform owner. Everyone after that is invited, and roles change in the console (below). Keep the login of the migrations out of the services that run all the time (D-119): whoever holds it can do what this command does.

**Inviting staff (P04-M2, D-192, D-193, D-195).** `invitation.rs` in the `staff` crate holds the rules.

| Rule | Where it holds |
|---|---|
| Only `platform.staff.manage` invites (owner, super administrator), with a reason and a confirmed identity | `Staff::invite`, in the staff transaction that writes |
| An invitation offering platform owner, super administrator or security administrator waits for a second person as a `staff.invite` request; carrying it out sends the email. Only an owner offers the owner role | The approval engine (ADR 0008), with D-148 when nobody else may approve |
| The link holds 32 random bytes after `#`, kept as a SHA-256 hash, works once and for 7 days. Sending again replaces it | `staff_invitation_links`; the worker makes the secret, in a staff transaction of whoever queued the email, so a sender who is no longer staff sends nothing |
| Accepting needs the invited address, confirmed, as one's own, two-step sign-in, and an account that never belonged to a workspace | `Staff::accept_invitation`, and the foreign key of D-140 |
| Accepting ends the account's other sessions and is recorded in its own history and the platform's | The same transaction |

**The tenant register and Organizer 360 (P04-M3, D-198).** Staff reach workspace data through the console functions of migration 0017 (ADR 0010), never through a policy on a tenant table. Each one runs as the schema's owner with a fixed search path, answers only inside a staff transaction, and masks addresses (`a•••@example.com`). The isolation test lists each function by name and fails for any other definer function, or one whose check is widened. A full owner address needs `platform.users.reveal` and a typed reason; the function that returns it writes the record in the same transaction, so no address leaves without one. Each staff member may see 100 full addresses a day.

**States set by staff (P04-M3 part 2, D-199).** The trigger of migration 0010 lets the application's login make only an owner's moves, so suspending and lifting a suspension go through `console_set_tenant_state` (migration 0018), which runs as the schema's owner, answers only in a staff transaction and makes those two moves alone; any other move, or a suspension without its kind, is refused by the database. It records the change for staff, tells the workspace in its own history without naming the staff member or the reason, and queues the owners' emails, all in the same transaction. Members are refused at their next request because tenancy admits nobody to a suspended workspace. An administrative suspension is a request for a second person that fails if the workspace changed state meanwhile; a security suspension never waits. The review afterwards that D-147 asks for is GAP-061.

**Controlled creation (P04-M3 part 3, D-291).** Staff set up a workspace through `console_create_tenant` (migration 0019), which runs as the schema's owner, answers only in a staff transaction, and makes the draft workspace, its owner invitation, the email job and both records in one transaction, so a failed step leaves nothing. Nobody is made a member: the owner joins by accepting the invitation with a confirmed address and two-step sign-in, the same checks as any invitation, so staff can neither give a workspace to an account of their choosing nor set a password. An invitation without a sender is Tick'Events'; a trigger refuses one from the application's login, and acceptance skips the sender check only for those. Retries are idempotent by a key, scoped to the staff member, and creation is limited per staff member and per address.

**The register of people (P04-M3 part 4, D-292).** Staff reach accounts through the functions of migration 0020 (ADR 0010), never through a policy on `users` for the application. The register is masked; a search with `@` matches a whole address only. A full address needs `platform.users.reveal` and a reason, is recorded, and shares the daily limit of owner addresses. Restricting an account (`users.status` `disabled`) ends its sessions in the same transaction, and `authenticate` and sign-in already refuse a disabled account, giving the same answer as a wrong password. Restricting, restoring and signing out need `platform.users.restrict`, a confirmed identity and a reason, refuse staff accounts, and never touch memberships. The person learns of it by email and in their own activity, without the staff member's name. No function returns a password, secret or recovery code, and none starts a session for the person. The review afterwards of a restriction is GAP-061.

**Changing staff access (P04-M2, D-193, D-194, D-196).** `change.rs` in the `staff` crate holds the rules; migration 0015 the ones the database keeps whatever the API does.

| Rule | Where it holds |
|---|---|
| Changing roles, suspending, restoring and ending sessions need `platform.staff.manage`, a confirmed identity and a reason | `Staff::change_roles`, `suspend`, `restore`, `end_member_sessions` |
| Nobody changes their own access | The code, and the policies on `staff_roles`, `staff_suspensions` and `sessions` (`user_id <> current_user_id()`). Nor does anyone decide on, or carry out, a request about themselves |
| Giving or taking platform owner, super administrator or security administrator, and restoring someone who holds one, waits for a second person (`staff.roles`, `staff.restore`). Only an owner changes the owner role or suspends another owner | The approval engine (ADR 0008). Carrying out checks the roles are still the ones asked about |
| Suspending applies at once: staff access stops at the next request and every session ends; the roles stay | `staff_suspensions`, read by `StaffTx` and `acting_as_staff()` |
| There is always an active platform owner who is not suspended | The code, and the trigger `staff_keeps_an_owner`, which takes the same lock as the code so that two changes at once cannot both pass |
| Whoever loses a right loses what they started with it: open requests of a kind that needs it, and open invitations | The same transaction as the change |
| The member gets an email for every change | A `staff.email` job, read in a staff transaction of whoever made the change |

### Profile, address, devices and activity (P03-M6)

`profile.rs`, `address.rs`, `known_device.rs` and `activity.rs` in the `accounts` crate hold the rules.

| Rule | Reason |
|---|---|
| A device is a random value in its own cookie (`__Host-tickevents-device`, 180 days), stored as a hash and forgotten, with its sessions, after 180 days unused. No fingerprinting (D-144) | A browser that was cleared, or a private window, counts as new; the notice says so rather than claiming to know the hardware |
| The first sign-in from a device sends its owner one email, naming browser and system. Confirming an address does not | The person sees a sign-in they did not make. Confirming an address is the person's first sign-in anyway |
| The session cookie lasts 7 days only when the person asks to stay signed in; otherwise it ends with the browser (D-143). The 12 hours without use apply to both | A shared computer forgets the session |
| Signing out everywhere ends every session, this one included | "Everywhere" must mean it |
| A person may name and forget their devices. Forgetting one ends its sessions | A lost phone can be shut out from another device |
| Changing the address needs a confirmed identity and a link sent to the new address, which only that person's session can use | A stolen session cannot move the account, and a mistyped address cannot take it |
| Asking for a new address answers the same whether it is taken or free, after at least half a second. The owner of a taken address gets the usual "you already have an account" email | Nobody finds out who has an account |
| Once confirmed, the old address is told, and every link sent before is void | A reset link sent to the old address cannot be used afterwards |
| An unconfirmed request is replaced by a newer one; requests are kept 30 days so that notices reach the right address | Only the latest choice counts |
| Wrong passwords and wrong codes, at sign-in and when confirming identity, are recorded in the account's history with browser and system | The person can see that someone tried. Only after 5 wrong codes, once a day, are they also emailed |
| A time zone must be one PostgreSQL knows of the form `Area/City`, or `UTC`. Language and country come from fixed lists | No free text reaches the places that will format dates and prices |

| What | Counted for | Limit |
|---|---|---|
| Asking for a new address | That address | 5 an hour |
| Asking for a new address | One person | 10 a day |
| Email that codes are being guessed | One person | 1 a day |

**Recent activity** shows the person's own account events, 50 at a time, newest first, with browser and system names and no network address.

**Not done yet:** a profile photo waits for file storage (P05). Mobile number, theme and date format are not stored. Undoing an address change from the old address needs a support contact (GAP-013, GAP-043).

**Emails** are sent as plain text and as HTML built in `server/src/letter.rs`. The HTML loads nothing from elsewhere, escapes all text, and takes its colours from the design tokens, which a test checks.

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
| A code for the second step | One account, wherever it is asked for | As the first row, forgotten after a day |
| The password asked for again in a session | One account | As the first row |
| Starting a passkey sign-in | One address | As the third row |
| A passkey answer | One address | 10 free, then waits from 30 seconds to 15 minutes, forgotten after an hour |
| A passkey confirming identity | One account | As the first row |
| Creating a workspace | One person | 10 a day |
| Sending invitations | One person | 100 a day, of which 5 to the same address, and 5 repeats of one invitation (D-167) |
| Offering ownership | One person | 10 a day (D-169) |
| Opening an invitation | One network address, or the person accepting | 300 an hour |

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
