# Requirements traceability

**Status:** Current on 2026-12-28. 157 requirements are tracked: 12 Verified, 3 Implemented, 3 Under testing, 9 In progress and 130 Planned.

Requirement wording lives only in [PRODUCT_REQUIREMENTS](../01-product/PRODUCT_REQUIREMENTS.md). This matrix links each one to its specification, acceptance criteria and evidence.

## How to use it

- **When planning a phase:** filter by phase, then add implementation tasks to the phase plan using the requirement ID.
- **When writing tests:** name them `TC-<requirement ID>-<n>`. A dash under Criteria means specific criteria must be written before that phase starts.
- **When finishing:** change the status and link evidence, such as a CI run and commit. No evidence means not Verified.

## Matrix

| Requirement | Release | Phase | Specification | Criteria | Status | Evidence |
|---|---|---|---|---|---|---|
| FR-ONB-001 | MVP | P05 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-ONB-002 | MVP | P05 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-ONB-003 | MVP | P05 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-ONB-004 | MVP | P09 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-ONB-005 | Post-MVP | P15 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-ONB-006 | MVP | P05 | [Phase 05 plan](../07-development/PHASE_05_PLAN.md) | – | Planned | – |
| FR-ONB-007 | MVP | P05 | [Phase 05 plan](../07-development/PHASE_05_PLAN.md) | – | Planned | – |
| FR-ONB-008 | MVP | P05 | [Phase 05 plan](../07-development/PHASE_05_PLAN.md) | – | Planned | – |
| FR-ONB-009 | MVP | P05 | [Phase 05 plan](../07-development/PHASE_05_PLAN.md) | – | Planned | – |
| FR-ONB-010 | MVP | P05 | [Phase 05 plan](../07-development/PHASE_05_PLAN.md) | – | Planned | – |
| FR-ONB-011 | MVP | P05 | [Phase 05 plan](../07-development/PHASE_05_PLAN.md) | – | Planned | – |
| FR-USR-001 | MVP | P03 | [Roles](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md) | P03-A9, REG-27 to REG-31 | Verified | Invitations and members pass their [tests](../../backend/crates/server/tests/integration/people.rs), and so do [ownership, states, security and history](../../backend/crates/server/tests/integration/governance.rs). Every screen passes its [journeys](../../tests/e2e/tests/workspaces.spec.ts) (P03-M11) |
| FR-EVT-001 | MVP | P06 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-EVT-002 | MVP | P06 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-EVT-003 | MVP | P06 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-EVT-004 | MVP | P06 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-EVT-005 | Post-MVP | P11 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-EVT-006 | MVP | P06 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-EVT-007 | Post-MVP | P15 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-EVT-008 | MVP | P06 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-EVT-009 | MVP | P06 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-EVT-010 | MVP | P06 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-EVT-011 | MVP | P06 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-EVT-012 | MVP | P06 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-EVT-013 | MVP | P06 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-EVT-014 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-015 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-016 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-017 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-018 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-019 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-020 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-021 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-022 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-023 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-024 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-025 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-026 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-027 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-028 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-029 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-EVT-030 | MVP | P06 | [Phase 06 plan](../07-development/PHASE_06_PLAN.md) | P06-A1 to A14 | Planned | – |
| FR-REG-001 | MVP | P08 | [Public marketplace](../05-functional-modules/PUBLIC_MARKETPLACE.md) | – | Planned | – |
| FR-REG-002 | MVP | P07 | [Public marketplace](../05-functional-modules/PUBLIC_MARKETPLACE.md) | – | Planned | – |
| FR-REG-003 | MVP | P07 | [Public marketplace](../05-functional-modules/PUBLIC_MARKETPLACE.md) | – | Planned | – |
| FR-REG-004 | MVP | P08 | [Phase 08 plan](../07-development/PHASE_08_PLAN.md) | P08-A1, A3, A4 | Planned | – |
| FR-REG-005 | MVP | P08 | [Phase 08 plan](../07-development/PHASE_08_PLAN.md) | P08-A1, A3, A4 | Planned | – |
| FR-REG-006 | MVP | P08 | [Phase 08 plan](../07-development/PHASE_08_PLAN.md) | P08-A1, A3, A4 | Planned | – |
| FR-DSN-001 | MVP | P07 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-DSN-002 | MVP | P08 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-DSN-003 | MVP | P07 | [Phase 07 plan](../07-development/PHASE_07_PLAN.md) | P07-A1 to A15 | Planned | – |
| FR-DSN-004 | MVP | P07 | [Phase 07 plan](../07-development/PHASE_07_PLAN.md) | P07-A1 to A15 | Planned | – |
| FR-DSN-005 | MVP | P07 | [Phase 07 plan](../07-development/PHASE_07_PLAN.md) | P07-A1 to A15 | Planned | – |
| FR-DSN-006 | MVP | P07 | [Phase 07 plan](../07-development/PHASE_07_PLAN.md) | P07-A1 to A15 | Planned | – |
| FR-DSN-007 | MVP | P07 | [Phase 07 plan](../07-development/PHASE_07_PLAN.md) | P07-A1 to A15 | Planned | – |
| FR-DSN-008 | MVP | P07 | [Phase 07 plan](../07-development/PHASE_07_PLAN.md) | P07-A1 to A15 | Planned | – |
| FR-DSN-009 | MVP | P07 | [Phase 07 plan](../07-development/PHASE_07_PLAN.md) | P07-A1 to A15 | Planned | – |
| FR-DSN-010 | MVP | P07 | [Phase 07 plan](../07-development/PHASE_07_PLAN.md) | P07-A1 to A15 | Planned | – |
| FR-DSN-011 | MVP | P07 | [Phase 07 plan](../07-development/PHASE_07_PLAN.md) | P07-A1 to A15 | Planned | – |
| FR-DSN-012 | MVP | P07 | [Phase 07 plan](../07-development/PHASE_07_PLAN.md) | P07-A1 to A15 | Planned | – |
| FR-DSN-013 | MVP | P07 | [Phase 07 plan](../07-development/PHASE_07_PLAN.md) | P07-A1 to A15 | Planned | – |
| FR-MKT-001 | MVP | P07 | [Public marketplace](../05-functional-modules/PUBLIC_MARKETPLACE.md) | – | Planned | – |
| FR-MKT-002 | MVP | P07 | [Public marketplace](../05-functional-modules/PUBLIC_MARKETPLACE.md) | – | Planned | – |
| FR-TKT-001 | MVP | P08 | [Ticketing engine](../05-functional-modules/TICKETING_ENGINE.md) | – | Planned | – |
| FR-TKT-002 | MVP | P08 | [Ticketing engine](../05-functional-modules/TICKETING_ENGINE.md) | – | Planned | – |
| FR-TKT-003 | MVP | P08 | [Ticketing engine](../05-functional-modules/TICKETING_ENGINE.md) | TKT-1 | Planned | – |
| FR-TKT-004 | MVP | P08 | [Ticketing engine](../05-functional-modules/TICKETING_ENGINE.md) | – | Planned | – |
| FR-TKT-005 | MVP | P08 | [Ticketing engine](../05-functional-modules/TICKETING_ENGINE.md) | – | Planned | – |
| FR-TKT-006 | Post-MVP; MVP proposed (D-271) | P15; P08 proposed (D-271) | [Ticketing engine](../05-functional-modules/TICKETING_ENGINE.md) | – | Planned | – |
| FR-TKT-007 | MVP | P08 | [Phase 08 plan](../07-development/PHASE_08_PLAN.md) | P08-A5 to A11 | Planned | – |
| FR-TKT-008 | MVP | P08 | [Phase 08 plan](../07-development/PHASE_08_PLAN.md) | P08-A5 to A11 | Planned | – |
| FR-TKT-009 | MVP | P08 | [Phase 08 plan](../07-development/PHASE_08_PLAN.md) | P08-A5 to A11 | Planned | – |
| FR-TKT-010 | MVP | P08 | [Phase 08 plan](../07-development/PHASE_08_PLAN.md) | P08-A5 to A11 | Planned | – |
| FR-TKT-011 | MVP | P08 | [Phase 08 plan](../07-development/PHASE_08_PLAN.md) | P08-A5 to A11 | Planned | – |
| FR-TKT-012 | MVP | P08 | [Phase 08 plan](../07-development/PHASE_08_PLAN.md) | P08-A5 to A11 | Planned | – |
| FR-TKT-013 | MVP | P08 | [Phase 08 plan](../07-development/PHASE_08_PLAN.md) | P08-A5 to A11 | Planned | – |
| FR-TKT-014 | MVP | P08 | [Phase 08 plan](../07-development/PHASE_08_PLAN.md) | P08-A5 to A11 | Planned | – |
| FR-TKT-015 | MVP | P08 | [Phase 08 plan](../07-development/PHASE_08_PLAN.md) | P08-A5 to A11 | Planned | – |
| FR-PAS-001 | MVP | P08 | [Ticketing engine](../05-functional-modules/TICKETING_ENGINE.md) | TKT-2, TKT-4 | Planned | – |
| FR-PAS-002 | MVP | P08 | [Ticketing engine](../05-functional-modules/TICKETING_ENGINE.md) | – | Planned | – |
| FR-PAS-003 | MVP | P08 | [Ticketing engine](../05-functional-modules/TICKETING_ENGINE.md) | – | Planned | – |
| FR-PAS-004 | MVP | P08 | [Ticketing engine](../05-functional-modules/TICKETING_ENGINE.md) | – | Planned | – |
| FR-ATT-001 | MVP | P08 | [Attendee portal](../05-functional-modules/ATTENDEE_PORTAL.md) | – | Planned | – |
| FR-ATT-002 | MVP | P05, P06 | [Attendee identity](../05-functional-modules/ATTENDEE_IDENTITY.md) | – | Planned | – |
| FR-ATT-003 | MVP | P06 | [Attendee identity](../05-functional-modules/ATTENDEE_IDENTITY.md) | – | Planned | – |
| FR-ATT-004 | MVP | P06 | [Attendee identity](../05-functional-modules/ATTENDEE_IDENTITY.md) | – | Planned | – |
| FR-ATT-005 | MVP | P08 | [Phase 08 plan](../07-development/PHASE_08_PLAN.md) | P08-A2, A12, A13 | Planned | – |
| FR-ATT-006 | MVP | P08 | [Phase 08 plan](../07-development/PHASE_08_PLAN.md) | P08-A2, A12, A13 | Planned | – |
| FR-ACC-001 | MVP | P10 | [Access control](../05-functional-modules/ACCESS_CONTROL.md) | – | Planned | – |
| FR-ACC-002 | MVP | P10 | [Access control](../05-functional-modules/ACCESS_CONTROL.md) | ACC-6, ACC-7 | Planned | – |
| FR-ACC-003 | MVP | P10 | [Access control](../05-functional-modules/ACCESS_CONTROL.md) | – | Planned | – |
| FR-ACC-004 | Post-MVP | P11 | [Access control](../05-functional-modules/ACCESS_CONTROL.md) | – | Planned | – |
| FR-ACC-005 | MVP | P10 | [Access control](../05-functional-modules/ACCESS_CONTROL.md) | – | Planned | – |
| FR-ACC-006 | MVP | P10 | [Access control](../05-functional-modules/ACCESS_CONTROL.md) | ACC-3 | Planned | – |
| FR-ACC-007 | MVP | P10 | [Access control](../05-functional-modules/ACCESS_CONTROL.md) | – | Planned | – |
| FR-ACC-008 | Future | P15 | [Access control](../05-functional-modules/ACCESS_CONTROL.md) | ACC-9 | Planned | – |
| FR-OPS-001 | Post-MVP | P11 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-COM-001 | MVP | P03, P08 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-COM-002 | Post-MVP | P11 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-PRM-001 | Post-MVP | P11 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-PAR-001 | Post-MVP | P11 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-RPT-001 | MVP | P12 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | FIN-G | Planned | – |
| FR-RPT-002 | MVP | P08 | [Organizer workspace](../05-functional-modules/ORGANIZER_WORKSPACE.md) | – | Planned | – |
| FR-ADM-001 | MVP | P04 | [Owner console](../05-functional-modules/PLATFORM_OWNER_CONSOLE.md) | – | Planned | – |
| FR-ADM-002 | MVP | P04 | [Owner console](../05-functional-modules/PLATFORM_OWNER_CONSOLE.md) | – | Planned | – |
| FR-ADM-003 | MVP | P04 | [Phase 04 plan](../07-development/PHASE_04_PLAN.md) | P04-A2 | Planned | – |
| FR-ADM-004 | MVP | P04 | [Phase 04 plan](../07-development/PHASE_04_PLAN.md) | P04-A4, A5 | Implemented | Creation ([tests](../../backend/crates/server/tests/integration/tenant_creation.rs), D-291) and suspension ([tests](../../backend/crates/server/tests/integration/tenant_states.rs), D-199) pass; manual device checks outstanding (GAP-032) |
| FR-ADM-005 | MVP | P04 | [Phase 04 plan](../07-development/PHASE_04_PLAN.md); [GLOBALIZATION](../04-architecture/GLOBALIZATION.md#as-built-p04-m4-part-1-d-294) | P04-A10 | Implemented (P04-M4 part 1, D-294): registers in the console; read by nothing until P05 and P06 | `integration/markets.rs`, `console/markets.test.tsx`, `e2e/tests/markets.spec.ts` |
| FR-ADM-005b | MVP | P04 | [Phase 04 plan](../07-development/PHASE_04_PLAN.md); [Integration architecture](../04-architecture/INTEGRATION_ARCHITECTURE.md#as-built-p04-m4-part-2-d-296) | P04-A10, T-27 | Implemented (P04-M4 part 2, D-296): integration registry and sealed credentials; nothing connects until P09 and P11 | `integration/integrations.rs`, `console/integrations.test.tsx`, `e2e/tests/integrations.spec.ts` |
| FR-ADM-006 | MVP | P04 | [Phase 04 plan](../07-development/PHASE_04_PLAN.md) | P04-A8 | Planned | – |
| FR-ADM-007 | MVP | P04 | [Phase 04 plan](../07-development/PHASE_04_PLAN.md) | P04-A12 | Planned | – |
| FR-ADM-008 | MVP | P04 | [Phase 04 plan](../07-development/PHASE_04_PLAN.md) | P04-A11 | Planned | – |
| FR-ADM-009 | MVP | P04 | [Phase 04 plan](../07-development/PHASE_04_PLAN.md) | P04-A11 | Planned | – |
| FR-ADM-010 | MVP | P04 | [Phase 04 plan](../07-development/PHASE_04_PLAN.md) | P04-A7 | Planned | – |
| FR-BIL-001 | MVP for fee rules | P04 settings, P09, P12 | [Pricing strategy](../02-business/PRICING_STRATEGY.md); [Phase 04 plan](../07-development/PHASE_04_PLAN.md) | T-28 | In progress (P04-M5 parts 1, 2 and 4, D-304, D-305, D-323, D-324): plans with versions, prices per currency, trials and markets; subscriptions and the entitlement service; the one calculator for subscriptions and ticket fees, previews only; the discount register, where every discount waits for a second person and approved ones feed quotes. Charging in P12 | `core/src/pricing.rs`, `integration/plans.rs`, `integration/subscriptions.rs`, `integration/quotes.rs`, `integration/discounts.rs`, `console/plans.test.tsx`, `console/subscriptions.test.tsx`, `console/quote.test.tsx`, `console/discounts.test.tsx`, `e2e/tests/plans.spec.ts`, `e2e/tests/subscriptions.spec.ts`, `e2e/tests/discounts.spec.ts` |
| FIN-001 | MVP | P09 | [Payment integrations](../05-functional-modules/PAYMENT_INTEGRATIONS.md) | PAY-6 | Planned | – |
| FIN-002 | MVP | P09 | [Payment integrations](../05-functional-modules/PAYMENT_INTEGRATIONS.md) | PAY-1 | Planned | – |
| FIN-003 | MVP | P09 | [Payment integrations](../05-functional-modules/PAYMENT_INTEGRATIONS.md) | PAY-2, PAY-3 | Planned | – |
| FIN-004 | MVP | P01 | [Financial integrity](../05-functional-modules/FINANCIAL_INTEGRITY.md) | FIN-B, FIN-F | Under testing | [money.rs](../../backend/crates/core/src/money.rs) |
| FIN-005 | MVP | P09 | [Financial integrity](../05-functional-modules/FINANCIAL_INTEGRITY.md) | FIN-A | Planned | – |
| FIN-006 | MVP | P09 | [Financial integrity](../05-functional-modules/FINANCIAL_INTEGRITY.md) | FIN-D | Planned | – |
| FIN-007 | MVP | P09 | [Financial integrity](../05-functional-modules/FINANCIAL_INTEGRITY.md) | – | Planned | – |
| FIN-008 | MVP | P09 | [Financial integrity](../05-functional-modules/FINANCIAL_INTEGRITY.md) | FIN-C | Planned | – |
| FIN-009 | MVP | P09 | [Business model](../02-business/BUSINESS_MODEL.md) | – | Planned | – |
| SEC-001 | MVP | P03 | [Multi-tenancy](../04-architecture/MULTI_TENANCY.md) | TEN-1 to TEN-7 | Verified | [Migration](../../backend/migrations/0002_tenancy.sql) and [tests](../../backend/crates/server/tests/integration/tenancy.rs) pass, and every workspace endpoint is tested from another workspace (`workspaces.rs`). The [review](../08-quality-assurance/TENANT_ISOLATION_REVIEW.md) is approved (D-034); an outside review before real customer data (GAP-033) |
| SEC-002 | MVP | P03 | [Security architecture](../06-security-and-compliance/SECURITY_ARCHITECTURE.md) | S-1, S-2 | Verified | Every endpoint declared and refused to others (`workspaces.rs`) |
| SEC-003 | MVP | P03 | [Security architecture](../06-security-and-compliance/SECURITY_ARCHITECTURE.md) | – | Implemented | Argon2id, in [password.rs](../../backend/crates/accounts/src/password.rs), tested. Its cost is tuned on the host before launch |
| SEC-004 | MVP | P03 | [Security architecture](../06-security-and-compliance/SECURITY_ARCHITECTURE.md) | REG-23, REG-24, REG-32 to REG-34, REG-38, REG-39 | Verified | Tests pass for [accounts](../../backend/crates/server/tests/integration/second_step.rs) and, where it is mandatory, for [staff](../../backend/crates/server/tests/integration/staff.rs); screens in `security.spec.ts` |
| SEC-005 | MVP | P03 | [Security architecture](../06-security-and-compliance/SECURITY_ARCHITECTURE.md) | S-5, REG-25 | Verified | S-5 and REG-25 pass: [tests](../../backend/crates/server/tests/integration/accounts.rs), [devices](../../backend/crates/server/tests/integration/devices.rs); screens in `security.spec.ts` |
| SEC-006 | MVP | P03 | [Security architecture](../06-security-and-compliance/SECURITY_ARCHITECTURE.md) | S-6 | In progress | Trail is append-only: [tests](../../backend/crates/server/tests/integration/audit.rs). Every Phase 03 action records itself; later actions add theirs as they are built |
| SEC-007 | MVP | P03 | [Security architecture](../06-security-and-compliance/SECURITY_ARCHITECTURE.md) | – | In progress | Counting works: [tests](../../backend/crates/server/tests/integration/limits.rs). Applied to every account and invitation endpoint: [tests](../../backend/crates/server/tests/integration/accounts.rs). Checkout and public search follow with those features |
| SEC-008 | MVP | P05 | [Security architecture](../06-security-and-compliance/SECURITY_ARCHITECTURE.md) | S-8 | Planned | – |
| SEC-009 | MVP | P01 | [Security architecture](../06-security-and-compliance/SECURITY_ARCHITECTURE.md) | – | In progress | TLS support in place; applies from first hosting |
| SEC-010 | MVP | P01 | [Security architecture](../06-security-and-compliance/SECURITY_ARCHITECTURE.md) | S-3 | Under testing | Configuration tests; secret scan clean |
| SEC-011 | MVP | P01 | [Security architecture](../06-security-and-compliance/SECURITY_ARCHITECTURE.md) | S-4 | Under testing | [ci.yml](../../.github/workflows/ci.yml); scans run locally |
| SEC-012 | MVP | P09 | [Roles](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md) | – | Planned | – |
| SEC-013 | MVP | P08 | [Ticketing engine](../05-functional-modules/TICKETING_ENGINE.md) | TKT-6 | Planned | – |
| SEC-014 | MVP | P10 | [Access control](../05-functional-modules/ACCESS_CONTROL.md) | ACC-1, ACC-2 | Planned | – |
| SEC-015 | MVP | P08, P13 | [Data privacy](../06-security-and-compliance/DATA_PRIVACY.md) | – | Planned | – |
| SEC-016 | MVP | P13 | [Backup and recovery](../09-infrastructure/BACKUP_AND_RECOVERY.md) | – | Planned | – |
| SEC-017 | MVP | P03 | [Security architecture](../06-security-and-compliance/SECURITY_ARCHITECTURE.md) | P03-A12, REG-26, REG-38 | Verified | Profile, password, address, devices, sessions and activity pass their [tests](../../backend/crates/server/tests/integration/devices.rs) and [journeys](../../tests/e2e/tests/security.spec.ts) |
| SEC-018 | MVP | P03 | [Roles and permissions](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md) | P03-A10 | Verified | API (`workspaces.rs`, `governance.rs`) and screens (`workspaces.spec.ts`) pass |
| SEC-019 | MVP | P03 | [Roles and permissions](../06-security-and-compliance/ROLES_AND_PERMISSIONS.md) | P03-A11 | Verified | Staff rights come only from `staff_roles`, appointed by a server command: [tests](../../backend/crates/server/tests/integration/staff.rs). The console is P04 |
| SEC-020 | MVP | P03 | [Security architecture](../06-security-and-compliance/SECURITY_ARCHITECTURE.md) | – | Implemented | Recovery, password, two-step, new device, guessed codes and address changes are notified (`accounts.rs`, `second_step.rs`, `devices.rs`), as text and HTML, into the local folder. Real delivery waits for a domain and Resend (DEP-009) |
| SEC-021 | MVP | P05 | [Attendee identity](../05-functional-modules/ATTENDEE_IDENTITY.md) | – | Planned | – |
| SEC-022 | MVP | P06 | [Attendee identity](../05-functional-modules/ATTENDEE_IDENTITY.md) | – | Planned | – |
| SEC-023 | MVP | P06 | [Attendee identity](../05-functional-modules/ATTENDEE_IDENTITY.md) | – | Planned | – |
| NFR-RSP-001 | MVP | P02 | [Responsive design](../03-brand-and-design/RESPONSIVE_DESIGN.md) | RSP-1 to RSP-10 | Verified | All layouts at every matrix width; [report](../07-development/PHASE_02_REPORT.md#e-responsive-checks). Repeats for each new screen |
| NFR-ACC-001 | MVP | P02 | [Accessibility](../03-brand-and-design/ACCESSIBILITY.md) | A11Y-1 to A11Y-14 | In progress | Automated and keyboard checks pass; manual checks outstanding (GAP-032); [report](../07-development/PHASE_02_REPORT.md#f-accessibility) |
| NFR-THM-001 | MVP | P02 | [Design system](../03-brand-and-design/DESIGN_SYSTEM.md) | – | Verified | Light, dark and system themes, remembered in the browser |
| NFR-TOK-001 | MVP | P02 | [Design tokens](../03-brand-and-design/DESIGN_TOKENS.md) | – | Verified | [tokens.css](../../apps/web/src/styles/tokens.css), its contrast test and the colour check |
| NFR-GLB-001 | MVP | P01 | [Globalization](../04-architecture/GLOBALIZATION.md) | – | In progress | Money and time types hold no default market |
| NFR-GLB-002 | MVP | P01 | [Globalization](../04-architecture/GLOBALIZATION.md) | – | In progress | UTC clock; event timezones come in P06 |
| NFR-GLB-003 | MVP | P02 | [Globalization](../04-architecture/GLOBALIZATION.md) | – | Verified | Text in catalogues through React Intl; lint rule and pseudo-language tests (P02-M8) |
| NFR-PWA-001 | MVP | P10 | [Access control](../05-functional-modules/ACCESS_CONTROL.md) | – | Planned | – |
| NFR-PRF-001 | MVP | P13 | [QA strategy](../08-quality-assurance/QA_STRATEGY.md) | – | Planned | – |
| NFR-ENV-001 | MVP | P01 | [Environments](../09-infrastructure/ENVIRONMENT_STRATEGY.md) | – | In progress | Environment setting; only development exists |
| NFR-DOC-001 | MVP | P00 | [Definition of done](../07-development/DEFINITION_OF_DONE.md) | – | In progress | – |

## Source register

P001 is Development Prompt 001, received 2026-12-12. P002 is Development Prompt 002, received 2026-12-13. P003 is Development Prompt 003, received 2026-12-14; its sections are mapped in the [prompt register](PROMPT_REGISTER.md#p003-section-map). § numbers are their sections. IMG numbers are the supplied images, in order; IMG-21 onwards came with P002. IMG-15, 16, 21, 23 and 24 are stored in the [asset folder](../../assets/brand/README.md). The others are screenshots that were transcribed into these documents and not stored.

| ID | Content |
|---|---|
| IMG-01 | Target customers |
| IMG-02 | Dashboard concept |
| IMG-03 | Module list |
| IMG-04 | Business hierarchy |
| IMG-05 | Event Book, statuses, Event 360 tabs |
| IMG-06 | Event Studio workflow |
| IMG-07 | Digital attendee card, EventAxis version |
| IMG-08 | Ticket categories and prices |
| IMG-09 | Scanning equipment options |
| IMG-10 | Scanner screen concept |
| IMG-11 | Scan results and actions |
| IMG-12 | Seven-phase, 22-week roadmap (superseded) |
| IMG-13 | Organizer workspace concept |
| IMG-14 | Five separate records; Ticket Book |
| IMG-15 | Brand board 01 |
| IMG-16 | Brand board 02 |
| IMG-17 | Product ecosystem |
| IMG-18 | Attendee pass, Tick'Events version |
| IMG-19 | Technology stack |
| IMG-20 | Fifteen-step development journey |
| IMG-21 | P002 summary board with logo versions and icon sizes |
| IMG-22 | Illustrative foundation screen and phase list |
| IMG-23 | "TE" monogram |
| IMG-24 | "TE" monogram with wordmark, for dark backgrounds |
| IMG-25 | The same file as IMG-24, sent again as the approved logo |
| IMG-26 | The owner's 16-step roadmap, 2026-12-17: one development prompt for each phase. Recorded in the [roadmap](../07-development/DEVELOPMENT_ROADMAP.md#sequence); picture not stored |
| IMG-27 | P006 concept: one verified number with three events; the completed one is cleaned up, the others keep access, and the number stays free for future events. Recorded in [ATTENDEE_IDENTITY](../05-functional-modules/ATTENDEE_IDENTITY.md); picture not stored |
| IMG-28 | P006 concept: an interactive demonstration of three event accesses for one number, completed one by one. Labelled by its author as a demonstration that creates no records; picture not stored |
| IMG-29 | P006 concept: modules from organizer and attendee onboarding through the Event Book to cleanup and retention. Matches the plan's design rules; picture not stored |
| IMG-30 | P006 concept: the attendee's mobile screen, with event photo, mobile number and "no password or permanent account required". Its photo has no recorded licence (GAP-003), its wordmark is not the approved logo, and it preselects Kenya; see the conflicts in the decision log. Picture not stored |
| IMG-31 | P006 concept: organizer onboarding, step 2 of 9, with four organizer groups. Basis for D-164; picture not stored |
| IMG-32 | P008/P009 concept: four cards: a self-service registration form; "Buy ticket" with three categories, a promotion code and tax; a phone showing a festival poster with a QR to scan; conference badges. Picture not stored |
| IMG-33 | P008 concept: template examples: wedding invitation, technology conference with three speaker photos, basketball poster, "Register now" poster with a QR. Its photos and designs have no recorded licence and one carries a third party's watermark; inspiration only (D-258, R-030). Picture not stored |
| IMG-34 | P008 concept, "Target design experience": a typographic poster over a photograph and a festival poster. Photos without a recorded licence; inspiration only. Picture not stored |
| IMG-35 | P009 concept, "Intended attendee experience": discover an event, select a ticket, register with a mobile number (country and code preselected for Kenya, a sample name, nationality), receive a digital ticket with an illustrative QR. Prices in KES; no market is fixed in the product. Picture not stored |
| IMG-36 | P009 concept: the attendee pass, CR80 landscape, QR on the left, name, category, date, nationality and a ticket number `TE-TKT-2027-000001` on the right, footer with the company name, and switches for a masked mobile number and nationality. Basis for D-279. Picture not stored |
| IMG-37 | P009 concept: booking with three categories, exact counts left ("108 available"), at most ten per order, an illustrative 10% discount and an order summary. Basis for D-275. Picture not stored |

Where sources disagree, the newer prompt's text takes precedence, then the older prompt, then images. Conflicts are listed in the [decision log](DECISION_LOG.md#conflicts-found-in-source-material).
