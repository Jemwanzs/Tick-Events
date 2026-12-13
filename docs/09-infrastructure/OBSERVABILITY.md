# Observability

**Status:** Proposed. Structured logs start in P01; the rest grows with each phase. No tool has been chosen beyond the host's own logs and metrics.

**In place now:** JSON logs outside development, levels set by `LOG_LEVEL`, one line per request with ID, route, status and duration, start, stop and migration events, the cause of every failed readiness check, and health endpoints. Addresses, headers and bodies are not logged.

## Signals

| Signal | Content | From |
|---|---|---|
| Logs | JSON: time, level, event, request ID, tenant ID, duration. No personal data or secrets | P01 |
| Health | Live and ready endpoints | P01 |
| Metrics | Requests, errors, latency, database connections, job queue age | P03 |
| Business signals | Orders, payments, admissions, exceptions | P08 to P10 |
| Traces | Request to query to job | P09, if logs are not enough |
| Frontend errors | Crashes and failed requests, without personal data | P05 |
| Uptime | External check from outside the host | First real environment |

One request ID travels from browser to API to job to provider call. Users see it on error screens, so support can find the cause.

## Alerts that matter

| Condition | Level |
|---|---|
| Cross-tenant check fails, or ledger is out of balance | S1 |
| API not ready | S1 |
| Scan errors or delay above target during an event | S1 |
| No payment callbacks while payments are pending | S2 |
| Forged callbacks | S2 |
| Oldest job waiting more than 5 minutes | S2 |
| Reconciliation differences unresolved after a day | S3 |
| Sign-in failures far above normal | S3 |
| Backup missing | S2 |
| Spending above limit | S3 |

Each alert names an owner and a runbook. Alerts that never lead to action are removed. Thresholds need tuning with real traffic.

## Event-day view

For each live event: admissions per minute, results by type, scanner connections, response time, and the last successful scan by gate.

## Retention

Application logs 30 days; security and audit records follow [DATA_PRIVACY](../06-security-and-compliance/DATA_PRIVACY.md#retention-proposed-d-215).
