# Environment strategy

**Status:** Three separate environments are Approved (P001 §4). Details Proposed. Nothing is provisioned.

| | Development | Staging | Production |
|---|---|---|---|
| Where | Each developer's machine | Railway | Railway |
| Purpose | Build and test | Integration, UAT, rehearsal | Real customers |
| Data | Generated | Generated | Real |
| Payments | Simulated or sandbox | Sandbox | Live |
| Email and SMS | Captured locally | Approved test recipients only | Real |
| Deploys from | Working copy | `main`, after CI | Approved release tag |
| Access | Developer | Team | Named operators |
| Created | P01 | After P01, with approval | P13, or earlier for a pilot |

A pilot with real attendees is production in every way that matters: security, backups, privacy and support. It must never run on staging.

## Rules

1. The same container image moves from staging to production. Only configuration differs.
2. Each environment has its own database, credentials, storage and keys.
3. Production data is never copied elsewhere.
4. Staging shows a clear banner, blocks search engines and requires access control.
5. Live payment credentials are refused outside production, and sandbox ones inside it.
6. Configuration is checked at startup. A missing or invalid value stops the application.

## Configuration

Read from environment variables. Names and safe examples live in `.env.example`; the first set is in [PHASE_01_PLAN](../07-development/PHASE_01_PLAN.md#environment-variables). Business settings such as fees and market rules live in the database with a history, not in environment variables.

## Pull request previews

Useful later for interface review. They add cost and need isolated databases, so they are deferred until staging works well.
