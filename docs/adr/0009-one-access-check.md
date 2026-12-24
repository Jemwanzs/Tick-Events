# 0009. Decide every use of a feature with one access check

- **Status:** Accepted
- **Date:** 2026-12-24
- **Decision ID:** D-150
- **Approved by:** Product owner, with the [Phase 04 plan](../07-development/PHASE_04_PLAN.md#who-may-use-a-feature-d-150) (D-032)
- **Requirements:** P005 §5, §16, §17, §41, P04-A1, P04-A8

## Context

From Phase 04 on, whether someone may use a feature depends on six things: the session, the workspace's state, the market, feature flags, the plan and the role. If each module compared these itself, they would drift apart, and a flag could end up granting something a permission refuses.

## Options

| Option | Benefits | Drawbacks |
|---|---|---|
| One function in the backend that answers "may this person use this feature here?" | Same answer for the same facts; one place to test | Every module has to call it |
| Checks inside each module | No shared dependency | Repeated logic, drift, gaps |
| A policy engine or policy language | Expressive rules | A new technology; rules leave the type system |

## Decision

One check in Rust. It takes the facts and returns either yes or the first "no" together with its reason. It asks in the fixed order of the plan: session and second step, workspace state, market, flag, plan entitlement, role permission. A flag can only switch a feature off or narrow who sees it. It can never grant a permission. An unknown feature or flag answers no.

For the console, the same idea applies to staff: a staff route names one permission. The staff transaction confirms the role and that permission in the same transaction that does the work (`Staff::open`). Someone who is not staff gets the answer of a missing address (404). Staff without the permission get 403.

## Consequences

- Modules never compare plans or roles themselves. They ask the check.
- Menus in the browser are built from the permissions the API returns. They are for showing the right controls only. The API checks every request again.
- The six-part check is built in P04-M5, when flags, markets and plans exist. Until then, the session, workspace state and role checks of Phase 03 already apply.

## Security, tenancy and money

Deny by default: a missing fact is a "no". The check reads only the caller's own workspace. It has no effect on money: what a plan includes is a setting, and nothing charges in Phase 04.

## How it will be checked

Table-driven unit tests cover every order of yes and no. A generated test shows that adding a flag never turns a "no" from a permission into a "yes". The integration tests of P03-M10 already prove the staff boundary: the same 404 as a missing address for everyone else, and 403 for a role without the permission.

## Revisit when

Checks become measurably slow (more than 5 ms of a request), or a rule appears that cannot be expressed in the fixed order.
