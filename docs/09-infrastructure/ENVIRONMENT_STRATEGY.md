# Environment strategy

**Status:** Three separate environments are Approved (P001 §4). Details Proposed. A private staging copy exists since 2026-12-20 (D-177); production has only the web app.

| | Development | Staging | Production |
|---|---|---|---|
| Where | Each developer's machine | Railway | Railway |
| Purpose | Build and test | Integration, UAT, rehearsal | Real customers |
| Data | Generated | Generated | Real |
| Payments | Simulated or sandbox | Sandbox | Live |
| Email and SMS | Captured locally | Approved test recipients only | Real |
| Deploys from | Working copy | `main`, after CI | Approved release tag |
| Access | Developer | Team | Named operators |
| Created | P01 | After P01, with approval | P13, or earlier for a pilot |

A pilot with real attendees is production in every way that matters: security, backups, privacy and support. It must never run on staging.

## Rules

1. The same container image moves from staging to production. Only configuration differs.
2. Each environment has its own database, credentials, storage and keys.
3. Production data is never copied elsewhere.
4. Staging shows a clear banner, blocks search engines and requires access control.
5. Live payment credentials are refused outside production, and sandbox ones inside it.
6. Configuration is checked at startup. A missing or invalid value stops the application.

## Configuration

Read from environment variables. [.env.example](../../.env.example) holds names and safe examples.

| Variable | Service | Required | Development | Staging and production |
|---|---|---|---|---|
| `APP_ENV` | API, worker, migrate | Yes | `development` | `staging` or `production` |
| `PORT` | API, web | No | 8080 | Set by Railway |
| `DATABASE_URL` | API, worker | Yes | Local login | Secret: the `tickevents_app` login |
| `MIGRATION_DATABASE_URL` | Migrate | Yes | Local login | Secret: the `tickevents_migrator` login |
| `DATABASE_MAX_CONNECTIONS` | API, worker | No | 10 | Set from the database's own limit |
| `DATABASE_CONNECT_TIMEOUT_SECONDS` | API, worker | No | 3 | 3 |
| `REQUEST_TIMEOUT_SECONDS` | API | No | 15 | 15 |
| `REQUEST_MAX_BODY_BYTES` | API | No | 65536 | 65536 until uploads exist |
| `LOG_LEVEL` | API, worker, migrate | No | `info` | `info` |
| `ALLOWED_ORIGINS` | API | No | Empty | Empty while the web service passes on `/api` |
| `WEB_ORIGIN` | API, worker | Outside development | `http://127.0.0.1:5173` | The site's address, such as `https://example.com`. Links in emails start with it, and only its pages may make changes |
| `LIMITS_KEY` | API | Outside development | A new one at each start | Secret: 64 random hexadecimal digits, the same for every copy of the API. Make one with `openssl rand -hex 32` |
| `ENCRYPTION_KEYS` | API | Yes | None. `.env.example` has one for development, refused elsewhere | Secret: 64 random hexadecimal digits, the same for every copy of the API, made as above. Encrypts the secrets of authenticator apps. Keep a copy in a password manager: without it, everyone who uses two-step sign-in needs a recovery code. [How to replace it](../06-security-and-compliance/SECURITY_ARCHITECTURE.md#two-step-sign-in-and-confirming-identity-p03-m6) |
| `CLIENT_ADDRESS` | API | Outside development | `connection` | `x-real-ip`, which Railway documents as the visitor's address. Check it first (GAP-036) |
| `EMAIL_TRANSPORT` | Worker | Outside development | `folder` | `resend` |
| `EMAIL_FOLDER` | Worker | No | `../.local/mail` | Not used |
| `RESEND_API_KEY` | Worker | With `resend` | Not used | Secret: a key limited to sending |
| `EMAIL_FROM` | Worker | With `resend` | Not used | Sender on the verified domain |
| `EMAIL_TEST_RECIPIENTS` | Worker | With `resend`, outside production | Not used | Staging: the only addresses that receive email. Production: not used |
| `API_UPSTREAM` | Web | Yes | Not used | The API's private address |
| `WEB_DIAGNOSTICS` | Web build | No | On in the development server | Never set |
| `WEB_ACCOUNTS` | Web build | No | On in the development server. Adds the account pages | `true` in production since D-039, for testing; the Dockerfile passes it to the build. Terms are still missing (GAP-040) |
| `TEST_ADMIN_DATABASE_URL` | Tests | Tests only | Local administrator | Never set |

`APP_ENV` also decides behaviour: development listens only on this computer, writes readable logs and sends no HTTPS-only header. Automated tests create and drop their own databases, so they never touch development data.

**Differences from the examples in P002 §11:** `PORT` replaces `APP_PORT` because Railway sets that name. `LOG_LEVEL` replaces `RUST_LOG` so a typing mistake is reported. There is no `VITE_API_BASE_URL`: browser and API share one address, so a build holds no server address and works in every environment. Anything named `VITE_…` is public, and the project has none. Business settings such as fees and market rules live in the database with a history, not in environment variables.

## Pull request previews

Useful later for interface review. They add cost and need isolated databases, so they are deferred until staging works well.
