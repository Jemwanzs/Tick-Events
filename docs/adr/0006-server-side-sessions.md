# 0006. Keep sessions on the server

- **Status:** Accepted. Built in P03-M4 (`accounts` crate)
- **Date:** 2026-12-17
- **Decision ID:** D-111, D-130
- **Approved by:** Product owner, owner message 2026-12-17 (D-027)
- **Requirements:** SEC-005

## Context

Access must end at once when a member is removed, a password changes or a device is lost. Gate agents are the clearest case.

## Options

| Option | Benefits | Drawbacks |
|---|---|---|
| Sessions in PostgreSQL | Ended at once; people can see and end their sessions | One indexed lookup per request |
| Self-contained tokens | No lookup | Stay valid until they expire, unless a list of revoked tokens brings the lookup back |

## Decision

The browser holds a random value in a `Secure`, `HttpOnly`, `SameSite` cookie. The database holds only its hash. Sessions end after 12 hours unused and after 7 days at most; for platform staff, 30 minutes and 12 hours (D-130).

## Consequences

Every signed-in request reads the database, which it does anyway to confirm membership. The worker clears expired sessions every hour. An ended session is deleted at once; the account's history keeps the record.

## Security, tenancy and money

A stolen database gives no usable session. The value is replaced at sign-in and when rights change. Changing requests also check the origin. A session identifies a person, never a tenant. No effect on money.

## How it will be checked

S-5, with tests for fixation, expiry, ending one or all sessions, and requests from another origin.

## Revisit when

The session lookup is a measurable share of request time.
