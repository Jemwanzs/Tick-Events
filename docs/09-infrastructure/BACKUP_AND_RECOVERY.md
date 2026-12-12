# Backup and recovery

**Status:** Proposed. Nothing is configured. Targets need approval (D-232). Recovery must be tested before any real data is stored.

## Targets

| Situation | Maximum data loss | Maximum downtime |
|---|---|---|
| Database failure | 5 minutes | 2 hours |
| Accidental deletion or bad release | 5 minutes | 4 hours |
| Loss of the hosting account or region | 24 hours | 2 days |

These are proposals. A two-hour outage during an event would still stop the gates, so venues need their own fallback. High availability lowers this risk and costs more.

## Layers

1. **Point-in-time recovery** on the production database. Railway's documentation describes weekly full and daily differential backups, with a restore window of about four weeks.
2. **Independent copy:** a daily encrypted export to a different provider and account. This covers loss of the hosting account, which the first layer does not. The location adds another data transfer question (C-02).
3. **File storage:** versioning, or a copy, for uploads. Generated passes can be rebuilt.
4. **Configuration:** code in Git; secrets in a separate protected store with at least two authorized people.

## After restoring

Restoring old data can break outside agreements. Before reopening:

1. Reconcile payments with the provider from the restore point onwards.
2. Compare admissions with scanner records where possible.
3. Apply deletions of personal data requested since the backup.
4. Prevent messages from being sent twice.
5. Check ledger balance and tenant isolation.

## Drills

| Drill | When |
|---|---|
| Restore to an isolated database and time it | Before the first pilot, then quarterly |
| Restore the independent copy | Before launch, then twice a year |
| Full rehearsal with the runbook | P13 |

## Drill log

| Date | Type | Data loss | Duration | Result |
|---|---|---|---|---|
| – | None performed | – | – | – |
