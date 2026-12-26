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

Each approval scenario of P005 §44 is an integration test on real PostgreSQL in P04-M2 (`backend/crates/server/tests/integration/approvals.rs`): approving one's own request, two approvals at once, a right lost before execution, a changed target, an expired request, and the single-approver wait.

## As built (P04-M2)

- The engine is in the `staff` crate (`approval.rs`), with `approval_requests` and `approval_actions` under forced row-level security. The database itself refuses an approval by the requester unless the request records that no second person was available (`approval_requests_second_person`), and allows one open request per target.
- The person who asked, or the one who approved, may carry it out; either needs the action's permission and a fresh confirmation of identity. If the target changed since the request, the request fails with `TARGET_CHANGED` and nothing is changed.
- Expiry is lazy: a request past its time answers as expired, and is marked so at the next action on it. No job is needed.
- Every active platform owner gets an email for each request, through the worker (`staff.email`).
- Whether anyone else may approve is answered by one SECURITY DEFINER function, `staff_role_holders()` (D-190, approved D-037).
- The first kind is `setting.change` (D-189). The second is `staff.invite` (D-193, P04-M2 part 2b-1): an invitation offering the owner, super administrator or security administrator role is sent only once approved. It cannot be resubmitted, because it names an address; the person who asked invites again. Part 2b-2 adds `staff.roles` (giving or taking one of those roles) and `staff.restore` (ending the suspension of someone who holds one, D-196). Neither is resubmitted. The member a request is about takes no part in deciding or carrying it out, and is left out when D-148 asks whether anyone else could approve. Whoever loses the right a kind needs has their open requests of that kind cancelled, with the note `right_lost`.

## Revisit when

SyncScore names a second approver (GAP-041): the single-approver path then stops applying. Also revisit when workspaces start using the engine.
