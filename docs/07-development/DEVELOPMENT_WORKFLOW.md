# Development workflow

**Status:** Approved (P001 §18). Applies to every milestone and to every contributor, human or assistant.

| Step | Do | Output |
|---|---|---|
| 1 | Review the approved scope | Requirement IDs in scope |
| 2 | Inspect the existing implementation | Notes on what exists |
| 3 | Identify dependencies and affected components | Impact list |
| 4 | Define the implementation plan | Milestones |
| 5 | Identify risks and acceptance criteria | Testable criteria |
| 6 | Implement in small, coherent increments | Reviewable changes |
| 7 | Run relevant automated checks | Results |
| 8 | Verify functional integration | Evidence from the running system |
| 9 | Verify responsive behaviour | [Matrix](../08-quality-assurance/RESPONSIVE_TEST_MATRIX.md) results |
| 10 | Verify security and data integrity | Negative tests |
| 11 | Run regression checks | Results |
| 12 | Update documentation | Same change |
| 13 | Review the Git diff | No stray or secret content |
| 14 | Prepare a meaningful commit | See [GIT_WORKFLOW](GIT_WORKFLOW.md) |
| 15 | Report results and outstanding issues | Honest summary |
| 16 | Obtain approval before the next major milestone | Decision log entry |

## Scale it sensibly

A typo fix needs steps 6, 7, 13 and 14. Anything touching money, admission, tenancy or authentication needs every step.

## When something blocks the plan

- **A business rule is missing:** add it to the [decision log](../10-project-governance/DECISION_LOG.md), recommend an answer and ask. Continue with work that does not depend on it.
- **A defect is found outside the scope:** record it in the [bug register](../08-quality-assurance/BUG_REGISTER.md). Fix it separately, unless it is critical.
- **The plan is wrong:** stop, explain, propose a change. Do not quietly build something else.
- **A test fails:** fix the cause. Do not weaken the test.

## Temporary work

Mock data, simulated integrations and placeholders need a visible label, an entry in the [technical debt register](../10-project-governance/TECHNICAL_DEBT_REGISTER.md), a removal phase and approval. They never reach production unlabelled.

## Ending a session

Leave the branch building, or say exactly what is broken. Update [PROJECT_STATUS](../10-project-governance/PROJECT_STATUS.md) and [SESSION_HANDOVER](../10-project-governance/SESSION_HANDOVER.md).
