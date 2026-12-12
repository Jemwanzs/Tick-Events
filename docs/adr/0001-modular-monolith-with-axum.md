# 0001. Build the backend as a modular monolith with Axum

- **Status:** Accepted
- **Date:** 2026-12-12
- **Decision ID:** D-101
- **Approved by:** Product owner, recorded as D-015
- **Requirements:** FR-TKT-003, FIN-002, SEC-014

## Context

Ticket stock, payment confirmation, pass issue and admission must stay consistent under simultaneous use. The team is small, and there is no traffic yet that would justify separate services. Rust is fixed by D-001.

## Options

| Option | Benefits | Drawbacks |
|---|---|---|
| Modular monolith | Ordinary database transactions; one thing to deploy | Needs discipline to keep modules apart |
| Microservices | Independent scaling | Distributed consistency, more cost and operations |

For the HTTP layer, Axum was preferred to Actix Web because it is maintained with Tokio and uses the shared Tower middleware.

## Decision

One Rust codebase with separate crates per module, using Axum on Tokio. It runs as different commands of one binary.

## Consequences

Cross-module work stays simple and testable. Modules must use each other's public interfaces and never query each other's tables. A module can be extracted later if needed.

## Security, tenancy and money

Money and admission rules can rely on one transaction. A fault in one module can affect the whole process, so limits and timeouts apply to every request.

## How it will be checked

Crate dependencies have no cycles, which the compiler enforces. Reviews check that SQL stays within its own module.

## Revisit when

One module needs a clearly different scaling profile, release rhythm or security boundary, shown by measurement.
