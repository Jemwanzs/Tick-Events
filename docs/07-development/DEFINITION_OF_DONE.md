# Definition of done

**Status:** Quality gates Approved (P001 §17). Applies to every feature and milestone.

Mark each item Pass, Fail or Not applicable with a reason, and link the evidence. One unexplained blank means the work is not done.

## Functional integrity

- [ ] Business rules match the approved specification.
- [ ] Expected user journeys work from start to finish.
- [ ] Validation works in the backend.
- [ ] Errors and exceptions are handled and explained to the user.
- [ ] No incomplete, dead or misleading controls.

## Technical integrity

- [ ] The frontend uses the real backend, and the backend uses the real database.
- [ ] Migrations run on an empty database and on the previous version.
- [ ] The API contract and generated types agree.
- [ ] No known critical build or runtime errors.
- [ ] New dependencies follow the [policy](DEPENDENCY_POLICY.md).

## Security integrity

- [ ] Authentication and permissions are tested, including refusals.
- [ ] Tenant isolation is tested for every new table and endpoint.
- [ ] Sensitive data is absent from logs, links and responses that do not need it.
- [ ] Required audit records exist.
- [ ] No unresolved critical vulnerability.

## Interface integrity

- [ ] Phone, tablet and desktop widths checked against [RSP-1 to RSP-10](../03-brand-and-design/RESPONSIVE_DESIGN.md#acceptance-criteria).
- [ ] Light and dark modes checked.
- [ ] [Accessibility criteria](../03-brand-and-design/ACCESSIBILITY.md#acceptance-criteria) checked, including keyboard use.

## Testing integrity

- [ ] Unit, integration and end-to-end tests suit the risk.
- [ ] Negative and boundary cases covered.
- [ ] Regression suite passes.
- [ ] Concurrency and exact-money tests exist where relevant.
- [ ] No skipped test without an owner and a date.

## Documentation integrity

- [ ] Scope, architecture, API and data documentation updated where affected.
- [ ] Roadmap, decision log, gap register and traceability updated.
- [ ] Session handover updated.

## Words to use

**Implemented** means the code exists. **Verified** means the criteria passed with evidence. **Released** means users have it in production. Never use one for another.

## Milestone completion report

Scope delivered; criteria with evidence; tests run, passed and failed; known defects; open decisions; what was not done; requested approval.
