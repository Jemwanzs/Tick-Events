# System architecture

**Status:** Preliminary. The core stack is Approved; the modular monolith (D-101) and the rest are Proposed.

## Overview

```text
 Browser / installed PWA
 ├─ Web app: marketplace, attendee portal, organizer workspace, console
 └─ Scanner PWA (from Phase 10)
            │ HTTPS, JSON, /api/v1
            ▼
 ┌──────────────────────────────────────────┐
 │ Rust backend: one codebase, two processes │
 │  api     HTTP requests, webhooks, SSE     │
 │  worker  jobs: email, passes, reconcile   │
 │                                           │
 │  Modules: identity · tenancy · events     │
 │  ticketing · payments · ledger · access   │
 │  notifications · reporting · platform     │
 └──────────────┬─────────────────┬──────────┘
                ▼                 ▼
          PostgreSQL       Object storage (from P05)
                │
     Adapters → payment, email and messaging providers
```

## Why a modular monolith

Ticket stock, payment confirmation, pass issue and admission need consistent transactions. In one database they are ordinary transactions. Split across services, they would need distributed coordination before there is any load to justify it.

Discipline keeps the option to split later:

- Each module owns its tables. Other modules call its public interface and never query its tables.
- Dependencies between modules form no cycles. The compiler enforces this where modules are separate crates.
- Cross-module side effects travel as events through an outbox table.

**Reconsider when** one module needs a different scaling profile, release rhythm or security boundary. Scanning and the public marketplace are the likely first candidates.

## Runtime components

| Component | Purpose | From | Notes |
|---|---|---|---|
| `api` | Serves requests | P01 | Stateless; can run several replicas |
| `worker` | Background jobs | P03 | Same image, different command |
| Web app | React build | P01 | Files served by Caddy, which also passes `/api` to the backend (D-118, Proposed) |
| Scanner PWA | Gate application | P10 | Own service worker scope and small bundle |
| PostgreSQL | System of record | P01 | |
| Object storage | Uploads, generated files | P05 | Private by default |
| Redis | Not adopted | n/a | Add only on measured need |

## Background work

Business changes and their follow-up jobs are committed in the same PostgreSQL transaction (transactional outbox). Workers claim jobs with `FOR UPDATE SKIP LOCKED`, retry with increasing delays and move repeated failures to a visible failed state. Jobs can run more than once, so every handler is idempotent. (D-112)

Built in P03-M3 as the `jobs` crate and the `worker` command:

| Rule | Value |
|---|---|
| Jobs at once in one copy | 4; several copies can run together |
| Longest run | 60 seconds |
| Taken over from a worker that died | After 150 seconds |
| Attempts | 10, with delays from 30 seconds up to an hour: about three hours in all |
| Finished jobs | Deleted |
| Failed jobs | Kept with a short code until someone deals with them; a screen for this comes in P04 |

A job runs as the person and workspace it was saved for. A worker leaves kinds it does not know waiting, so old and new versions can run side by side. The worker also clears expired attempt counts every hour. When told to stop, it finishes the jobs in hand.

## Live updates

Server-Sent Events suit dashboards and gate counters, because data flows one way. Clients fall back to polling. WebSockets are used only if two-way messaging becomes necessary. (D-113)

## Public pages and search engines

Event pages must be indexable and show previews when shared in messaging apps. Those crawlers often do not run JavaScript. A plain single-page app would give them an empty page. Proposed: the Rust backend serves the HTML document for public event routes, with title, description, share tags and structured data filled in, and React takes over in the browser. This keeps the approved stack. Prove it at the start of Phase 07. (D-120)

## Quality attributes

| Attribute | Approach |
|---|---|
| Consistency | Database constraints and transactions for stock, money and admission |
| Security | [SECURITY_ARCHITECTURE](../06-security-and-compliance/SECURITY_ARCHITECTURE.md), [MULTI_TENANCY](MULTI_TENANCY.md) |
| Availability | Stateless replicas, health checks, tested recovery. A single database is the main point of failure |
| Latency | The host has no African region. Keep scanning to one request and measure early from Kenya (R-004) |
| Observability | Request IDs from browser to job; see [OBSERVABILITY](../09-infrastructure/OBSERVABILITY.md) |
| Portability | Containers and standard PostgreSQL, so data is not locked to the host |

## Known weak points

- Every gate depends on the venue's connection while online-only admission is the rule. Procedures are in [ACCESS_CONTROL](../05-functional-modules/ACCESS_CONTROL.md#network-failure).
- On-sale peaks and gate peaks hit one database. Load tests must cover both together.
