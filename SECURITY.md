# Security policy

## Reporting a vulnerability

Report privately to the repository owner or your SyncScore Limited contact. Do not open an issue, post in a shared channel or include customer data in the report. Say what you found, how to reproduce it and what it could affect.

A dedicated security contact address has not been set up yet (GAP-013 in the [gap register](docs/10-project-governance/GAP_REGISTER.md)). It must exist before any public launch.

## Supported versions

No version has been released.

## Never commit

Passwords, API secrets, database credentials, private keys, production environment files, customer or attendee data, payment credentials or sensitive logs.

If a secret is committed, treat it as compromised: revoke and rotate it first, then tell the repository owner. Removing it from the latest commit is not enough.

## How security is designed

- [Security architecture](docs/06-security-and-compliance/SECURITY_ARCHITECTURE.md)
- [Threat model](docs/06-security-and-compliance/THREAT_MODEL.md)
- [Incident management](docs/06-security-and-compliance/INCIDENT_MANAGEMENT.md)
- [Security test plan](docs/08-quality-assurance/SECURITY_TEST_PLAN.md)
