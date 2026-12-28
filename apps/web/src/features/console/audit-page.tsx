import { useInfiniteQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';

import { ApiError } from '../../shared/api/client';
import { knownText, tc } from '../../shared/i18n/console';
import { Button } from '../../shared/ui/button';
import { Problem } from '../account/problem';
import { Moment } from '../account/security/moment';
import { Waiting } from '../account/security/waiting';
import { ConsolePage, NotAllowed, staffRoleName } from './console-page';
import { platformHistoryQuery, type PlatformRecord } from './queries';
import { amount, roleList, settingName, settingUnit } from './words';
import { useConsole } from './use-console';

const PERMISSION = 'platform.audit.read';

/** What was done to the platform itself, newest first. */
export function AuditPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.menu.audit')} lead={tc('console.audit.lead')}>
      {may(PERMISSION) ? <Records /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Records(): ReactNode {
  const { person } = useConsole();
  const { data, error, refetch, hasNextPage, fetchNextPage, isFetchingNextPage } = useInfiniteQuery(
    platformHistoryQuery(person),
  );
  // A role lost since the console opened: say so, rather than offer to try again.
  if (error instanceof ApiError && error.code === 'NOT_ALLOWED') return <NotAllowed />;
  if (!data) {
    return (
      <Waiting
        error={error}
        onRetry={() => {
          void refetch();
        }}
      />
    );
  }
  const records = data.pages.flatMap(({ items }) => items);
  return (
    <>
      {records.length === 0 ? (
        <p>{tc('console.audit.none')}</p>
      ) : (
        <ol className="activity measure">
          {records.map((record) => (
            <Entry key={record.id} record={record} />
          ))}
        </ol>
      )}
      {error !== null && <Problem error={error} />}
      {hasNextPage && (
        <div>
          <Button
            variant="secondary"
            isPending={isFetchingNextPage}
            onClick={() => {
              void fetchNextPage();
            }}
          >
            {tc('console.audit.older')}
          </Button>
        </div>
      )}
    </>
  );
}

/** What one record says happened, in a sentence. */
export function recordText(record: PlatformRecord): string {
  const by = record.by ?? tc('console.audit.server');
  const named = record.targetName ?? tc('console.audit.someone');
  // A setting is named by its key, which has a name of its own.
  const target = record.targetKind === 'setting' ? settingName(named) : named;
  return (
    knownText(`console.audit.action.${record.action}`, { by, target }) ??
    tc('console.audit.action.other')
  );
}

/** The changes a record holds that mean something to a reader. Ids are left out. */
export function changeLines(record: PlatformRecord): { label: string; value: string }[] {
  const changes = record.changes as Record<string, { from?: unknown; to?: unknown } | undefined>;
  const lines: { label: string; value: string }[] = [];
  const role = changes.role?.to;
  if (typeof role === 'string') {
    lines.push({ label: tc('console.audit.field.role'), value: staffRoleName(role) });
  }
  const roles = roleList(changes.roles?.to);
  if (roles) lines.push({ label: tc('console.audit.field.roles'), value: roles });
  const value = changes.value;
  const unit = record.targetName ? settingUnit(record.targetName) : undefined;
  if (record.targetKind === 'setting' && typeof value?.to === 'number' && unit) {
    const from = typeof value.from === 'number' ? `${amount(unit, value.from)} → ` : '';
    lines.push({ label: tc('console.audit.field.value'), value: from + amount(unit, value.to) });
  }
  if (typeof changes.suspended?.to === 'boolean') {
    const state = changes.suspended.to ? 'console.audit.suspended' : 'console.audit.restored';
    lines.push({ label: tc('console.audit.field.access'), value: tc(state) });
  }
  const sessions = changes.sessions?.from;
  if (typeof sessions === 'number') {
    lines.push({
      label: tc('console.audit.field.sessions'),
      value: tc('console.audit.sessionsEnded', { count: sessions }),
    });
  }
  if (changes.rightLost?.to === true) {
    lines.push({ label: tc('console.audit.field.why'), value: tc('console.audit.rightLost') });
  }
  if (changes.noSecondPerson?.to === true) {
    lines.push({ label: tc('console.audit.field.noSecondPerson'), value: tc('console.audit.yes') });
  }
  // Credentials are named by their fields: no record holds a value (D-296).
  const fields = (record.changes as { fields?: unknown }).fields;
  if (
    record.targetKind === 'integration' &&
    Array.isArray(fields) &&
    fields.every((field) => typeof field === 'string')
  ) {
    lines.push({ label: tc('console.audit.field.fields'), value: fields.join(', ') });
  }
  return lines;
}

/** One record in a list of them. */
export function Entry({ record }: { record: PlatformRecord }): ReactNode {
  const lines = changeLines(record);
  return (
    <li>
      <span className="activity-what">{recordText(record)}</span>
      {lines.length > 0 && (
        <ul className="activity-changes">
          {lines.map(({ label, value }) => (
            <li key={label}>
              <span className="muted">{label}:</span> {value}
            </li>
          ))}
        </ul>
      )}
      {record.reason && <span>{tc('console.audit.reason', { reason: record.reason })}</span>}
      <span className="muted">
        <Moment at={record.occurredAt} />
      </span>
    </li>
  );
}
