# 0008. Approve sensitive console actions through one request engine in PostgreSQL

- **Status:** Accepted
- **Date:** 2026-12-24
- **Decision ID:** D-147, D-148
- **Approved by:** Product owner, with the [Phase 04 plan](../07-development/PHASE_04_PLAN.md#approvals-d-147-d-148) (D-032)
- **Requirements:** P005 §36, P04-A2, P04-A3

## Context

Some console actions are too dangerous for one person: changing a platform owner, suspending or closing a workspace, publishing prices, opening a market, changing integration credentials, broad announcements, loosening a security rule, and commercial overrides above a set limit (D-147). SyncScore has one person who may approve today (D-032), so the engine must work without a second person and still not hide that one was missing (D-148). Workspaces will need the same engine later (D-029).

## Options

| Option | Benefits | Drawbacks |
|---|---|---|
| One request engine: a request row, its actions, and the change carried out from the request | One set of rules and tests; every action recorded the same way | Each sensitive action has to describe itself as a request |
| A rule in each module | Close to the code it protects | Rules drift apart; double clicks and lost rights get handled differently in each place |
| An outside workflow service | Ready-made screens | New infrastructure (design rule 6); data leaves PostgreSQL |

## Decision

One engine. A request names its kind, its target, the change it would make, a reason, and who asked for it. Its states are those of the plan. It is approved by another person who holds both `platform.approvals.review` and the permission of the action. Approving does not carry out the change. Carrying it out happens in its own transaction, which locks the request, checks again that the action is still allowed and the target is unchanged, makes the change, and marks the request carried out. A request is carried out once at most.

With only one approver, the request waits 24 hours, every platform owner is told, and then the same person confirms it with a fresh second step. The request then records that no second person approved it (D-148).

## Consequences

- A sensitive action has no direct route. Its only route is creating a request.
- Two clicks on "approve" or "carry out" give one result, because the row is locked and its state is checked.
- A right lost between approval and execution stops the execution.
- Requests expire. An expired or failed request is never revived: a new one is started.
- Containing an attack (stopping an account, a session or a workspace) happens at once and is reviewed afterwards, within the period set in settings.

## Security, tenancy and money

Platform requests and workspace requests are kept apart: workspace requests carry `tenant_id` under forced row-level security, and platform requests have none. Commercial overrides use whole minor units and basis points. Nothing in this engine moves money.

## How it will be checked

Each approval scenario of P005 §44 is an integration test on real PostgreSQL in P04-M2: approving one's own request, two approvals at once, a right lost before execution, a changed target, an expired request, and the single-approver wait.

## Revisit when

SyncScore names a second approver (GAP-041): the single-approver path then stops applying. Also revisit when workspaces start using the engine.
