import { useInfiniteQuery } from '@tanstack/react-query';
import { useId, type ReactNode } from 'react';
import { useSearchParams } from 'react-router';

import { tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Button } from '../../shared/ui/button';
import { ClipboardList } from '../../shared/ui/icons';
import { TextLink } from '../../shared/ui/link';
import { StatusBadge } from '../../shared/ui/status-badge';
import { EmptyState } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage } from './console-page';
import { approvalsQuery, type ApprovalRequest, type Listing } from './queries';
import { ConsoleUnread } from './refusal';
import { useConsole } from './use-console';
import { requestText, statusName, statusTone } from './words';

const columns: readonly Column<ApprovalRequest>[] = [
  {
    id: 'what',
    header: tc('console.approvals.what'),
    role: 'identifier',
    cell: (request) => (
      <TextLink to={`${consoleBase}/approvals/${request.id}`}>{requestText(request)}</TextLink>
    ),
  },
  {
    id: 'status',
    header: tc('console.approvals.status'),
    role: 'status',
    cell: ({ status }) => <StatusBadge tone={statusTone(status)}>{statusName(status)}</StatusBadge>,
  },
  {
    id: 'by',
    header: tc('console.approvals.by'),
    priority: true,
    cell: ({ requestedBy }) => requestedBy,
  },
  {
    id: 'asked',
    header: tc('console.approvals.asked'),
    cell: ({ createdAt }) => <Moment at={createdAt} />,
  },
  {
    id: 'expires',
    header: tc('console.approvals.expires'),
    cell: ({ expiresAt }) => <Moment at={expiresAt} />,
  },
];

/**
 * Requests that wait for someone else's approval, and those that have finished.
 * Reviewers see every request; anyone else on the staff sees their own.
 */
export function ApprovalsPage(): ReactNode {
  const { person } = useConsole();
  const showId = useId();
  const [search, setSearch] = useSearchParams();
  const status: Listing = search.get('status') === 'closed' ? 'closed' : 'open';
  const { data, error, refetch, hasNextPage, fetchNextPage, isFetchingNextPage } = useInfiniteQuery(
    approvalsQuery(person, status),
  );
  return (
    <ConsolePage title={tc('console.menu.approvals')} lead={tc('console.approvals.lead')}>
      <div className="filter-bar">
        <div className="field">
          <label className="field-label" htmlFor={showId}>
            {tc('console.approvals.show')}
          </label>
          <select
            id={showId}
            className="select"
            value={status}
            onChange={(event) => {
              setSearch(event.target.value === 'closed' ? { status: 'closed' } : {});
            }}
          >
            <option value="open">{tc('console.approvals.open')}</option>
            <option value="closed">{tc('console.approvals.closed')}</option>
          </select>
        </div>
      </div>
      <DataRegister
        label={tc('console.approvals.register')}
        rows={data?.pages.flatMap(({ items }) => items) ?? []}
        rowKey={({ id }) => id}
        rowLabel={requestText}
        columns={columns}
        error={
          !data && (
            <ConsoleUnread
              error={error}
              onRetry={() => {
                void refetch();
              }}
            />
          )
        }
        empty={
          <EmptyState
            icon={ClipboardList}
            title={tc(
              status === 'open' ? 'console.approvals.noneOpen' : 'console.approvals.noneClosed',
            )}
          />
        }
      />
      {hasNextPage && (
        <div>
          <Button
            variant="secondary"
            isPending={isFetchingNextPage}
            onClick={() => {
              void fetchNextPage();
            }}
          >
            {tc('console.approvals.more')}
          </Button>
        </div>
      )}
    </ConsolePage>
  );
}
