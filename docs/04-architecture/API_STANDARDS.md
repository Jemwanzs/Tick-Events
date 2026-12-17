# API standards

**Status:** Versioned, strongly typed API is Approved (P001 §4). Conventions are Proposed beyond what Phase 01 uses: health, system status, errors and request IDs. The generated contract is [openapi.json](../../backend/openapi.json).

## Shape

- REST-style JSON over HTTPS under `/api/v1`. Health endpoints are unversioned.
- The OpenAPI document is generated from Rust types. TypeScript types are generated from it. CI fails if the committed output is out of date.
- The API is private to Tick'Events clients until a public API is approved.

## Conventions

| Topic | Rule |
|---|---|
| Names | Plural nouns, kebab-case paths, camelCase fields |
| IDs | Opaque strings |
| Time | RFC 3339 in UTC; event resources also return their IANA timezone |
| Money | `{ "amount": 150000, "currency": "KES" }`, with the amount in minor units |
| Lists | Cursor pagination: `?cursor=&limit=`; maximum 100 |
| Filtering and sorting | Documented allow-list |
| Unknown request fields | Rejected |
| Nulls | Omitted unless null carries meaning |

KES 1,500.00 is `150000`. Currencies have different numbers of decimals, so clients never divide by 100 by assumption.

## Errors

Use the RFC 9457 problem format:

```json
{
  "type": "https://errors.tickevents.example/ticket-unavailable",
  "title": "Not enough tickets left",
  "status": 409,
  "code": "TICKET_UNAVAILABLE",
  "requestId": "01J…",
  "errors": [{ "field": "items[0].quantity", "code": "EXCEEDS_STOCK" }]
}
```

Phase 01 omits `type` and `errors`, which are optional, until there are error pages and validated input. `code` is stable and translated by the client. The server always creates the request ID and ignores one sent by a caller. Responses never include stack traces, SQL or internal names.

| Status | Use |
|---|---|
| 400 / 422 | Malformed / fails validation |
| 401 / 403 | Not signed in / not permitted in own tenant |
| 404 | Missing, or belongs to another tenant |
| 409 | Conflict, stale version, or idempotency key reused with different content |
| 429 | Rate limited, with `Retry-After` |
| 5xx | Server fault, with request ID |

A scan that denies entry is a successful request: 200 with a result code. It is a business answer, not an API error.

## Safe retries

`POST` requests that create orders, payments, refunds or admissions require an `Idempotency-Key`. The server stores the key, a hash of the request and the response, scoped to the tenant and user.

## Concurrent editing

Editable resources return a version. Updates send it back, and a mismatch returns 409. Event Studio autosave depends on this when two colleagues edit the same event.

## Authentication

Browser clients use a secure, HTTP-only session cookie plus cross-site request forgery protection (D-111, approved; built in P03-M4). Tokens are not kept in browser storage. Webhook endpoints use the provider's own verification.

## Tenant context

Organizer routes name the workspace: `/api/v1/workspaces/{workspaceId}/events`. The backend checks membership on every request. The value in the URL selects a tenant; it never grants access.

## Versioning

Additive changes stay in `v1`. Breaking changes need a new version and a notice period. Installed scanner apps may lag behind, so the API reports a minimum supported client version.

## Health

| Endpoint | Meaning |
|---|---|
| `GET /health/live` | The process is running |
| `GET /health/ready` | The database is reachable and the schema is current |

| `GET /api/v1/status` | Public: the service can handle requests. Answers `{"status":"available"}`, or 503 with the usual error body |
| `GET /api/v1/system/status` | Developer detail, read from the database. Does not exist in production |

The first three show no versions, host names or causes to the public. Causes go to the log, under the request ID. The health addresses are for the host only; the web server does not pass them on. The OpenAPI document is a file in the repository and is not served.
