# 0003. One repository, one web app, separate scanner later

- **Status:** Accepted
- **Date:** 2026-12-12
- **Decision ID:** D-104, D-105, D-106, D-115
- **Approved by:** Product owner, recorded as D-015
- **Requirements:** NFR-PWA-001, NFR-RSP-001

## Context

Four experiences share login, design and API code. The scanner has different needs: a small download and a controlled update schedule.

## Options

| Option | Benefits | Drawbacks |
|---|---|---|
| One web app plus a scanner app | Little duplication; each visitor loads only their area | Code splitting must be maintained |
| One app per experience | Hard separation | Repeated setup, shared packages from day one |

## Decision

`apps/web` holds the marketplace, attendee portal, organizer workspace and console. `apps/scanner` is added in Phase 10. npm workspaces and Node.js 24 LTS manage the frontend. TypeScript API types are generated from the backend's OpenAPI document.

## Consequences

Shared code stays in `apps/web` until the scanner needs it, and then moves to `packages/`.

## Security, tenancy and money

Console code reaches the browser of anyone who requests it, so protection must come from the backend.

## How it will be checked

CI fails when generated API files differ from the committed ones. Bundle sizes are measured from Phase 02.

## Revisit when

The console needs network-level separation, or the web app's build becomes slow.
