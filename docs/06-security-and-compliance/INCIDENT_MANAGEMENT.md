# Incident management

**Status:** Proposed draft. Named people, contacts and tools are missing (GAP-013). It must be completed and rehearsed before the first pilot with real attendees.

## Severity

| Level | Meaning | Examples | First response (Proposed) |
|---|---|---|---|
| S1 | Live harm to people, money or data | Data exposed between tenants; gates down during an event; wrong payments | 15 minutes, any hour |
| S2 | Major function broken | Checkout failing; callbacks delayed | 1 hour |
| S3 | Limited problem with a workaround | One report wrong | Next working day |
| S4 | Minor | Cosmetic | Planned |

A live event raises an admission or payment problem by one level.

## Roles

Incident lead, technical lead, communications, recorder, and a management contact for legal decisions. One person may hold several roles in a small team, but the lead is always named.

## Steps

1. **Detect** through alerts, staff or customers.
2. **Declare** the level and the lead. Start a timeline.
3. **Contain:** block a device, end sessions, rotate a key, pause sales, or roll back.
4. **Preserve** logs and evidence before cleaning up.
5. **Fix and verify.**
6. **Communicate** with facts, effect, action and time of the next update.
7. **Review** within five working days, without blame. Add regression tests and risks.

## Personal data breach

Tell the management contact immediately. Deadlines for notifying the regulator and affected people are short, and some are counted in hours. Counsel must confirm the exact duties in C-01 and C-02 and write them here. When SyncScore acts as a processor, affected organizers must also be told promptly.

## Runbooks needed

| Runbook | Before |
|---|---|
| Gate outage during an event | P10 pilot |
| Cross-tenant exposure | P05 |
| Leaked secret | P01 |
| Payment provider outage | P09 |
| Suspected fraudulent event | P09 |
| Database restore | P13, or earlier if a pilot holds real data |

## Event-day readiness

For pilots: known event calendar, no deployments during events, a named contact on call, and a tested fallback at the venue.
