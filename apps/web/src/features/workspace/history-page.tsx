import { useInfiniteQuery, useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useSearchParams } from 'react-router';

import { tw } from '../../shared/i18n/workspace';
import { Button } from '../../shared/ui/button';
import { TextLink } from '../../shared/ui/link';
import { Problem } from '../account/problem';
import { Moment, useMoments } from '../account/security/moment';
import { changeLines, recordText, type RoleLabel } from './history';
import { roleName } from './names';
import { nameOfRole } from './permissions';
import { historyQuery, rolesQuery, type AuditRecord } from './queries';
import { Unread } from './refusal';
import { useWorkspace } from './use-workspace';
import { WorkspacePage } from './workspace-page';

/**
 * What happened in the workspace, newest first, perhaps about one member only. Their id
 * may stand in the address: it names no one outside the workspace.
 */
export function HistoryPage(): ReactNode {
  const { place, workspace, may } = useWorkspace();
  const [search] = useSearchParams();
  const member = search.get('member') ?? undefined;
  const { data, error, refetch, hasNextPage, fetchNextPage, isFetchingNextPage } = useInfiniteQuery(
    historyQuery(place, member),
  );
  // The workspace's own roles have names only for someone who may read them.
  const roles = useQuery({ ...rolesQuery(place), enabled: may('tenant.roles.read') });
  const roleLabel: RoleLabel = (id) => {
    const role = roles.data?.items.find((one) => one.id === id);
    if (role) return nameOfRole(role);
    const known = roleName({ id });
    return known === tw('workspace.role.other') ? tw('workspace.history.aRole') : known;
  };
  const records = data?.pages.flatMap(({ items }) => items) ?? [];
  const base = `/workspaces/${workspace.id}`;

  return (
    <WorkspacePage title={tw('workspace.history.title')} lead={tw('workspace.history.lead')}>
      {member !== undefined && (
        <p className="cluster">
          <span>{aboutText(member, records)}</span>
          <TextLink to={`${base}/history`}>{tw('workspace.history.all')}</TextLink>
        </p>
      )}
      {data ? (
        records.length === 0 ? (
          <p>{tw('workspace.history.none')}</p>
        ) : (
          <ol className="activity measure">
            {records.map((record) => (
              <Entry key={record.id} record={record} roleLabel={roleLabel} />
            ))}
          </ol>
        )
      ) : (
        <Unread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      )}
      {data && error !== null && <Problem error={error} />}
      {hasNextPage && (
        <div>
          <Button
            variant="secondary"
            isPending={isFetchingNextPage}
            onClick={() => {
              void fetchNextPage();
            }}
          >
            {tw('workspace.history.older')}
          </Button>
        </div>
      )}
    </WorkspacePage>
  );
}

/** Whom the history is limited to, by the name its records give. */
function aboutText(member: string, records: readonly AuditRecord[]): string {
  for (const record of records) {
    if (record.by?.membershipId === member) return tw('workspace.history.about', record.by);
    if (record.targetId === member && record.targetName) {
      return tw('workspace.history.about', { name: record.targetName });
    }
  }
  return tw('workspace.history.aboutSomeone');
}

function Entry({ record, roleLabel }: { record: AuditRecord; roleLabel: RoleLabel }): ReactNode {
  const moments = useMoments();
  const lines = changeLines(record, roleLabel, moments);
  return (
    <li>
      <span className="activity-what">{recordText(record, roleLabel)}</span>
      {lines.length > 0 && (
        <ul className="activity-changes">
          {lines.map(({ label, value }) => (
            <li key={label}>
              <span className="muted">{label}:</span> {value}
            </li>
          ))}
        </ul>
      )}
      {record.reason && <span>{tw('workspace.history.reason', { reason: record.reason })}</span>}
      <span className="muted">
        <Moment at={record.occurredAt} />
      </span>
    </li>
  );
}
