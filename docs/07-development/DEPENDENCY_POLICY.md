# Dependency policy

**Status:** Evaluation criteria Approved (P001 §4). Process Proposed.

## Approval levels

| Change | Approval |
|---|---|
| Core technology | Product owner, explicitly. Never by default |
| New external service, or anything with a cost | Product owner |
| Framework-level library (HTTP, database, routing, styling, sessions, jobs) | Product owner, through the decision log |
| Small runtime library | Reviewer, with the checklist in the pull request |
| Development-only tool | Reviewer |
| Patch or minor update | Passing CI |
| Major update | Reviewer, after reading the migration notes |

## Checklist

1. **Need:** can the standard library, the platform or an existing dependency do it?
2. **Security:** open advisories and response history.
3. **Maintenance:** recent releases, more than one maintainer if possible.
4. **Community:** real use at our scale.
5. **Compatibility:** Rust version, Node version, browsers, other libraries.
6. **Performance:** bundle size for the frontend, compile time and memory for the backend.
7. **Licence:** see below.
8. **Cost:** money and operations.
9. **Exit:** how hard is it to replace?

## Licences

| Accept | Ask first | Reject without legal advice |
|---|---|---|
| MIT, Apache-2.0, BSD, ISC, Zlib, Unicode, Unlicense; OFL for fonts | MPL-2.0, LGPL, unusual or custom | GPL, AGPL, SSPL, non-commercial, no licence |

CI checks licences from Phase 01.

## Maintenance

Commit lockfiles. Review updates weekly. Act on critical vulnerabilities within two working days and high ones within seven (Proposed). An exception needs a reason, an owner and an expiry date.

## Register

Approved libraries and reasons are kept in [TECHNOLOGY_STACK](../04-architecture/TECHNOLOGY_STACK.md). External services are in the [dependency register](../10-project-governance/DEPENDENCY_REGISTER.md).
