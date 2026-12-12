# 0002. Use SQLx with forward-only migrations

- **Status:** Accepted
- **Date:** 2026-12-12
- **Decision ID:** D-102
- **Approved by:** Product owner, recorded as D-015
- **Requirements:** SEC-001, SEC-014, FIN-004

## Context

The design depends on row-level security, conditional updates and explicit locking. These are easiest to review as plain SQL.

## Options

| Option | Benefits | Drawbacks |
|---|---|---|
| SQLx | Plain SQL, checked at build time; async; has migrations | Query metadata must be kept current |
| Diesel | Strong typing | Own query language; locking and security policies are less direct |
| SeaORM | Fast for simple screens | Hides the SQL that matters most here |

## Decision

SQLx, with checked queries and embedded, forward-only migrations. Query metadata is committed, so a build does not need a database.

## Consequences

CI must fail when committed query metadata is out of date. Developers write SQL directly.

## Security, tenancy and money

Migrations run with a separate login. The application login cannot change the schema.

## How it will be checked

Integration tests apply all migrations to an empty PostgreSQL database and test the privileges of each login.

## Revisit when

Build-time checking slows development badly, or SQLx stops being maintained.
