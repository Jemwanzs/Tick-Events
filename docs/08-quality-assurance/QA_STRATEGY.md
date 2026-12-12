# QA strategy

**Status:** Proposed. Quality gates are Approved and live in [DEFINITION_OF_DONE](../07-development/DEFINITION_OF_DONE.md). Tests exist for the Phase 01 foundation.

## Approach

Test most heavily where failure costs money, trust or privacy: tenant isolation, ticket stock, payment, ledger, admission. Use the cheapest test that can prove the point, and a real database wherever locking or isolation matters.

## Levels

| Level | Proves | Tools (Proposed) | Runs |
|---|---|---|---|
| Static | Format, types, lint, licences, secrets | rustfmt, clippy, ESLint, TypeScript, scanners | Every change |
| Unit | Rules and calculations | cargo test, Vitest | Every change |
| Generated cases | Money, states, limits hold for many inputs | Property-testing library | Every change |
| Integration | API with PostgreSQL, permissions, isolation | Rust tests with a real database | Every change |
| Contract | API types agree; provider adapters behave alike | OpenAPI comparison, adapter suite | Every change |
| Component | States, keyboard, accessibility | Vitest in a browser, axe | Every change |
| End-to-end | Critical journeys | Playwright in Chromium, WebKit, Firefox | Pull request for critical ones; nightly for all |
| Concurrency | No overselling or duplicate admission | Custom harness | Pull request for touched areas; nightly |
| Performance | Targets under load | Tool chosen in P08 | Before pilots and in P13 |
| Security | [SECURITY_TEST_PLAN](SECURITY_TEST_PLAN.md) | Automated and external | Every change; P13 |
| Manual | Real devices, print, usability | Checklist | Each milestone |

Playwright's WebKit is not the same as Safari on an iPhone. Camera, install and sound behaviour need real devices.

## Performance targets

Proposed starting values. Measure from a Kenyan mobile network, and adjust with evidence.

| Measure | Target |
|---|---|
| Scan to result, online, 95th percentile | 1.0 s |
| Server time to validate a scan, 95th percentile | 100 ms |
| Public event page, largest content visible, 75th percentile on mobile | 2.5 s |
| Common API reads, server time, 95th percentile | 200 ms |
| Sustained scans across the platform | 50 per second |
| Simultaneous checkouts for one event | 500, with no overselling |

## Test data

Generated, fictional and repeatable. Never production data. Include long names, names in several scripts, currencies with 0, 2 and 3 decimals, daylight saving changes, and two tenants in every isolation test.

## Defects

| Severity | Meaning | Rule |
|---|---|---|
| Critical | Data exposure, money error, duplicate admission, outage | Stop; fix before anything else |
| High | Key journey broken | Fix before the milestone closes |
| Medium | Impaired, with a workaround | Fix, or defer with approval |
| Low | Cosmetic | Backlog |

Record all in the [bug register](BUG_REGISTER.md). Every fix for a critical or high defect adds a [regression test](REGRESSION_TEST_REGISTER.md).

## Coverage

Track coverage to find untested code, not as a score to chase. Money, admission and permission code should have every branch tested.
