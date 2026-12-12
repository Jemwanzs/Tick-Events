# Project status

**Updated:** 2026-12-12

| Item | State |
|---|---|
| Current phase | P01 Full-stack foundation |
| Phase status | Under testing: complete locally; hosted CI and container not yet run |
| Last completed milestone | P00, approved 2026-12-12 (D-015) |
| Current milestone | P01-M7, waiting for permission to push the branch |
| Approved scope | [PHASE_01_PLAN](../07-development/PHASE_01_PLAN.md) |
| Deployment | Nothing deployed or provisioned |
| Remote repository | `main` holds Phase 00. Branch `feat/p01-foundation` is local only |
| **Next action** | **Owner approves pushing the branch. CI then runs, and any fault it finds is fixed before Phase 01 is approved** |

## Decisions needed now

1. Push `feat/p01-foundation` and open a pull request, so that CI can run.
2. Start legal advice on ticket money and data transfer (D-201, D-203).
3. Before Phase 02: confirm the colour palette (D-108) and supply logo files (GAP-001).

Everything else is in the [decision log](DECISION_LOG.md).

## Phase 01 acceptance

| Criterion | Result | Evidence |
|---|---|---|
| P01-A1 README leads to a working status page | Pass, with a limit | Followed in a fresh clone. Same computer, with compiled code reused; not a clean machine |
| P01-A2 Browser, API and PostgreSQL connected | Pass | Browser test reads a value that exists only in the database |
| P01-A3 Readiness fails without the database; liveness does not | Pass | Database stopped under a running API: live 200, ready 503, then recovery |
| P01-A4 Application login cannot change the schema or bypass rules | Pass | Nine forbidden statements refused; privileged logins refused at startup |
| P01-A5 All CI checks run and block on failure | **Not yet met** | Six deliberate faults and a planted secret were caught locally. The workflow has not run on GitHub |
| P01-A6 Generated API types match the backend | Pass | Regenerated without differences |
| P01-A7 No floating-point money | Pass | Generated tests; lint rule forbids floating-point arithmetic |
| P01-A8 No critical or high finding | Pass | cargo-deny, npm audit and gitleaks are clean |
| P01-A9 No business feature, paid service or deployment | Pass | Reviewed |
| P01-A10 Documentation matches what was built | Pass | Updated on this branch |

## Testing

Run on 2026-12-12 on Windows, with Node.js 24.24.0, Rust 1.96.1 and PostgreSQL 17.5.

| Check | Result |
|---|---|
| Rust tests | 32 passed |
| Frontend tests | 7 passed |
| Browser tests, Chromium | 5 passed |
| Format, lint, types | Pass |
| Documentation links | 379 resolve |
| Firefox and WebKit | Not run; CI only |
| Container build, non-root run, clean stop on Linux | Not run; Docker unavailable here |
| Docker database setup | Not run; same reason |

## Defects

None open. Found and fixed during the phase: low link contrast in dark mode, and a development API reachable from the local network.

## Security concerns

- No security contact yet (GAP-013).
- Branch protection state unknown (GAP-017).
- Overseas hosting of personal data needs legal advice before any pilot (D-203).

## Dependencies

Most urgent: legal adviser, payment providers, logo files. See the [dependency register](DEPENDENCY_REGISTER.md).

## Pending work

Phases 02 to 15, each awaiting its own approval.

## Phase 00 acceptance

Criteria from P001 §21.

| Criterion | Result | Evidence |
|---|---|---|
| Local directory inspected | Pass | Empty folder, no Git repository |
| Git configuration verified | Pass | `main`; `origin` is the official URL; remote reachable and has no branches |
| Existing work preserved | Pass | None existed locally or remotely |
| Documentation structure established | Pass | [Index](../README.md) |
| Vision and scope documented | Pass | [01-product](../01-product/PRODUCT_VISION.md) |
| Brand guidelines documented | Pass | Logo files still missing (GAP-001) |
| Core stack preserved | Pass | [TECHNOLOGY_STACK](../04-architecture/TECHNOLOGY_STACK.md) |
| Mobile-first standards established | Pass | [RESPONSIVE_DESIGN](../03-brand-and-design/RESPONSIVE_DESIGN.md) |
| Preliminary architecture documented | Pass | [SYSTEM_ARCHITECTURE](../04-architecture/SYSTEM_ARCHITECTURE.md) |
| Security and isolation documented | Pass | [SECURITY_ARCHITECTURE](../06-security-and-compliance/SECURITY_ARCHITECTURE.md), [MULTI_TENANCY](../04-architecture/MULTI_TENANCY.md) |
| Financial integrity documented | Pass | [FINANCIAL_INTEGRITY](../05-functional-modules/FINANCIAL_INTEGRITY.md) |
| Roadmap established | Pass | [DEVELOPMENT_ROADMAP](../07-development/DEVELOPMENT_ROADMAP.md) |
| CLAUDE.md created | Pass | [CLAUDE.md](../../CLAUDE.md) |
| Standards and quality gates established | Pass | [DEFINITION_OF_DONE](../07-development/DEFINITION_OF_DONE.md) |
| Decision, risk and gap registers established | Pass | This folder |
| Traceability established | Pass | [REQUIREMENTS_TRACEABILITY](REQUIREMENTS_TRACEABILITY.md) |
| Phase 01 planned | Pass | [PHASE_01_PLAN](../07-development/PHASE_01_PLAN.md) |
| References and links checked | Pass | Scripted check; see below |
| No application functionality built | Pass | No source code files |
| No infrastructure provisioned | Pass | Only Railway's public documentation was read |
| No secrets exposed | Pass | Pattern scan of text files; images reviewed by eye |
| Gaps and decisions reported | Pass | Registers in this folder |

## Status words

| Word | Meaning |
|---|---|
| Proposed | Suggested; nobody has agreed |
| Awaiting approval | Ready for the product owner's decision |
| Approved | Agreed by the product owner |
| Planned | Scheduled in a phase; not started |
| In progress | Being worked on |
| Implemented | Code exists; not yet proven |
| Under testing | Verification is running |
| Verified | Criteria passed, with evidence |
| Blocked | Cannot continue; reason recorded |
| Deferred | Postponed by decision |
| Released | In use in production |

Registers also use **Open** and **Closed** for questions, risks and gaps.
