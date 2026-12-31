import { useQuery } from '@tanstack/react-query';
import { useId, useState, type ReactNode } from 'react';

import { knownText, tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { FilterBar } from '../../shared/register/filter-bar';
import { Pagination } from '../../shared/register/pagination';
import { LifeBuoy } from '../../shared/ui/icons';
import { TextLink } from '../../shared/ui/link';
import { StatusBadge, type StatusTone } from '../../shared/ui/status-badge';
import { EmptyState } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import {
  SUPPORT_PAGE,
  supportCasesQuery,
  type SupportCaseEntry,
  type SupportFilter,
} from './queries';
import { ConsoleUnread } from './refusal';
import { useConsole } from './use-console';

/** Reading the support queue, and every step, reply and note on a case (D-329). */
export const SUPPORT_MANAGE = 'platform.support.manage';

/** The statuses of P005 §27, in the order a case usually goes. */
export const SUPPORT_STATUSES = [
  'open',
  'assigned',
  'in_progress',
  'awaiting_customer',
  'awaiting_internal_review',
  'reopened',
  'resolved',
  'closed',
] as const;

export const SUPPORT_CATEGORIES = [
  'account_access',
  'verification',
  'commercial',
  'technical',
  'security',
  'general',
] as const;

export const SUPPORT_PRIORITIES = ['low', 'normal', 'high', 'urgent'] as const;

const STATUS_TONES: Record<string, StatusTone> = {
  open: 'info',
  assigned: 'info',
  in_progress: 'info',
  awaiting_customer: 'warning',
  awaiting_internal_review: 'warning',
  reopened: 'info',
  resolved: 'success',
  closed: 'neutral',
};

/** A case's status in words, never by colour alone. A newer API may know one this page does not. */
export function SupportStatus({ status }: { status: string }): ReactNode {
  return (
    <StatusBadge tone={STATUS_TONES[status] ?? 'neutral'}>
      {knownText(`console.support.status.${status}`) ?? tc('console.support.other')}
    </StatusBadge>
  );
}

export function supportCategory(category: string): string {
  return knownText(`console.support.category.${category}`) ?? tc('console.support.other');
}

export function supportPriority(priority: string): string {
  return knownText(`console.support.priority.${priority}`) ?? tc('console.support.other');
}

/** How a case is named to people: S-12, as the person who opened it sees it. */
export function supportName(number: number): string {
  return tc('console.support.name', { number: String(number) });
}

/** What the queue shows first: every case that still needs work. */
const stillOpen: SupportFilter = {
  status: 'active',
  category: '',
  priority: '',
  assigned: '',
  q: '',
  page: 1,
};

/** The support queue: cases people opened, newest change first. */
export function SupportPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.menu.support')}>
      {may(SUPPORT_MANAGE) ? <Queue /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Queue(): ReactNode {
  const { person } = useConsole();
  const id = useId();
  const [filter, setFilter] = useState(stillOpen);
  const { data, error, refetch } = useQuery(supportCasesQuery(person, filter));
  const active =
    [filter.category, filter.priority, filter.assigned, filter.q.trim()].filter(Boolean).length +
    (filter.status === stillOpen.status ? 0 : 1);
  // Any other filter starts again at the first page.
  const change = (next: Partial<SupportFilter>) => {
    setFilter({ ...filter, page: 1, ...next });
  };
  const columns: readonly Column<SupportCaseEntry>[] = [
    {
      id: 'case',
      header: tc('console.support.case'),
      role: 'identifier',
      // The subject goes with the number, so a phone shows what the case is about.
      cell: (one) => (
        <span className="stack">
          <TextLink to={`${consoleBase}/support/${one.id}`}>{supportName(one.number)}</TextLink>
          <span>{one.subject}</span>
        </span>
      ),
    },
    {
      id: 'status',
      header: tc('console.registers.status'),
      role: 'status',
      cell: ({ status }) => <SupportStatus status={status} />,
    },
    {
      id: 'priority',
      header: tc('console.support.priority'),
      priority: true,
      cell: ({ priority }) => supportPriority(priority),
    },
    {
      id: 'category',
      header: tc('console.support.category'),
      cell: ({ category }) => supportCategory(category),
    },
    {
      id: 'requester',
      header: tc('console.support.requester'),
      cell: ({ requesterName }) => requesterName,
    },
    {
      id: 'agent',
      header: tc('console.support.agent'),
      cell: ({ assignedName }) => assignedName ?? tc('console.support.nobody'),
    },
    {
      id: 'updated',
      header: tc('console.support.updated'),
      cell: ({ updatedAt }) => <Moment at={updatedAt} />,
    },
  ];
  return (
    <section className="stack">
      <p>{tc('console.support.lead')}</p>
      <FilterBar
        activeCount={active}
        onClear={() => {
          setFilter(stillOpen);
        }}
      >
        <div className="field">
          <label className="field-label" htmlFor={`${id}-q`}>
            {tc('console.support.search')}
          </label>
          <input
            id={`${id}-q`}
            className="input"
            type="search"
            autoComplete="off"
            maxLength={200}
            value={filter.q}
            onChange={(event) => {
              change({ q: event.target.value });
            }}
          />
        </div>
        <div className="field">
          <label className="field-label" htmlFor={`${id}-status`}>
            {tc('console.registers.status')}
          </label>
          <select
            id={`${id}-status`}
            className="select"
            value={filter.status}
            onChange={(event) => {
              change({ status: event.target.value });
            }}
          >
            <option value="active">{tc('console.support.stillOpen')}</option>
            <option value="">{tc('console.support.anyStatus')}</option>
            {SUPPORT_STATUSES.map((status) => (
              <option key={status} value={status}>
                {tc(`console.support.status.${status}`)}
              </option>
            ))}
          </select>
        </div>
        <div className="field">
          <label className="field-label" htmlFor={`${id}-category`}>
            {tc('console.support.category')}
          </label>
          <select
            id={`${id}-category`}
            className="select"
            value={filter.category}
            onChange={(event) => {
              change({ category: event.target.value });
            }}
          >
            <option value="">{tc('console.support.anyCategory')}</option>
            {SUPPORT_CATEGORIES.map((category) => (
              <option key={category} value={category}>
                {tc(`console.support.category.${category}`)}
              </option>
            ))}
          </select>
        </div>
        <div className="field">
          <label className="field-label" htmlFor={`${id}-priority`}>
            {tc('console.support.priority')}
          </label>
          <select
            id={`${id}-priority`}
            className="select"
            value={filter.priority}
            onChange={(event) => {
              change({ priority: event.target.value });
            }}
          >
            <option value="">{tc('console.support.anyPriority')}</option>
            {SUPPORT_PRIORITIES.map((priority) => (
              <option key={priority} value={priority}>
                {tc(`console.support.priority.${priority}`)}
              </option>
            ))}
          </select>
        </div>
        <div className="field">
          <label className="field-label" htmlFor={`${id}-assigned`}>
            {tc('console.support.agent')}
          </label>
          <select
            id={`${id}-assigned`}
            className="select"
            value={filter.assigned}
            onChange={(event) => {
              const assigned = event.target.value;
              change({ assigned: assigned === 'me' || assigned === 'nobody' ? assigned : '' });
            }}
          >
            <option value="">{tc('console.support.anyone')}</option>
            <option value="me">{tc('console.support.me')}</option>
            <option value="nobody">{tc('console.support.nobody')}</option>
          </select>
        </div>
      </FilterBar>
      <DataRegister
        label={tc('console.support.cases')}
        rows={data?.items ?? []}
        rowKey={(one) => one.id}
        rowLabel={(one) => supportName(one.number)}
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
            icon={LifeBuoy}
            title={tc(active > 0 ? 'console.support.noneFound' : 'console.support.none')}
          />
        }
      />
      {data && data.total > SUPPORT_PAGE && (
        <Pagination
          page={filter.page}
          pageSize={SUPPORT_PAGE}
          total={data.total}
          onPageChange={(page) => {
            setFilter({ ...filter, page });
          }}
        />
      )}
    </section>
  );
}
