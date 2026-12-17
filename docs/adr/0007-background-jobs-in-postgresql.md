# 0007. Queue background jobs in PostgreSQL

- **Status:** Accepted. Built in P03-M3
- **Date:** 2026-12-17
- **Decision ID:** D-112
- **Approved by:** Product owner, owner message 2026-12-17 (D-027)
- **Requirements:** SEC-003

## Context

Verification and recovery emails must be sent if, and only if, the change behind them was saved. Later phases add ticket delivery and payment follow-up.

## Options

| Option | Benefits | Drawbacks |
|---|---|---|
| A PostgreSQL table | Saved in the same transaction as the change; nothing new to run or pay for | Adds load to the main database |
| Redis or a message broker | Very high throughput | A second system to run and secure; a crash between the two can lose or invent a job |

## Decision

A `jobs` table, written in the same transaction as the change. A `worker` command in the same program claims jobs with `FOR UPDATE SKIP LOCKED` and retries with growing delays. Repeated failures stay visible.

## Consequences

A job can run more than once, for example after a crash, so every handler must be safe to repeat. Finished jobs must be cleared.

## Security, tenancy and money

A tenant's job stores its tenant and sets it before it runs. Payloads hold references, never secrets or message text. Payment jobs rely on the same rule that repeating is harmless.

## How it will be checked

Tests with two workers competing, a worker stopped in mid-job, and a job whose change was rolled back.

## Revisit when

Jobs wait more than a few seconds at normal load after the queries have been tuned.
