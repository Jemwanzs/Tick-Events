import { useQuery } from '@tanstack/react-query';
import { useEffect, useId, useState, type ReactNode } from 'react';

import { knownText, tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { FilterBar } from '../../shared/register/filter-bar';
import { Pagination } from '../../shared/register/pagination';
import { Button } from '../../shared/ui/button';
import { Building2 } from '../../shared/ui/icons';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { StatusBadge, type StatusTone } from '../../shared/ui/status-badge';
import { EmptyState } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { tenantsQuery, type TenantFilter, type TenantSummary } from './queries';
import { ConsoleUnread } from './refusal';
import { useConsole } from './use-console';

export const TENANTS_PERMISSION = 'platform.tenants.read';
/** Setting up a workspace for an organizer (D-291). */
export const CREATE_PERMISSION = 'platform.tenants.create';

/** The states of D-142, in their order of life. */
const STATES = [
  'draft',
  'pending_verification',
  'active',
  'restricted',
  'suspended',
  'archived',
  'closed',
] as const;

const tones: Partial<Record<string, StatusTone>> = {
  active: 'success',
  pending_verification: 'info',
  restricted: 'warning',
  suspended: 'error',
};

/** A workspace's state in words. A newer API may know one this page does not. */
export function TenantState({ state }: { state: string }): ReactNode {
  return (
    <StatusBadge tone={tones[state] ?? 'neutral'}>
      {knownText(`console.tenants.state.${state}`) ?? tc('console.tenants.state.other')}
    </StatusBadge>
  );
}

const everything: TenantFilter = { search: '', state: '', sort: 'name', page: 1 };

/** Waits until typing pauses, so that not every letter is a request. */
export function useSettled(value: string): string {
  const [settled, setSettled] = useState(value);
  useEffect(() => {
    const timer = setTimeout(() => {
      setSettled(value);
    }, 300);
    return () => {
      clearTimeout(timer);
    };
  }, [value]);
  return settled;
}

const columns: readonly Column<TenantSummary>[] = [
  {
    id: 'name',
    header: tc('console.tenants.name'),
    role: 'identifier',
    cell: (tenant) => <TextLink to={`${consoleBase}/tenants/${tenant.id}`}>{tenant.name}</TextLink>,
  },
  {
    id: 'state',
    header: tc('console.tenants.state'),
    role: 'status',
    cell: ({ state }) => <TenantState state={state} />,
  },
  {
    id: 'owner',
    header: tc('console.tenants.owner'),
    role: 'value',
    cell: ({ owner }) =>
      owner ? (
        <span className="grid">
          <span>{owner.name}</span>
          <span className="muted">{owner.email}</span>
        </span>
      ) : (
        tc('console.tenants.noOwner')
      ),
  },
  {
    id: 'members',
    header: tc('console.tenants.members'),
    align: 'end',
    priority: true,
    cell: ({ members }) => members,
  },
  {
    id: 'created',
    header: tc('console.tenants.created'),
    cell: ({ createdAt }) => <Moment at={createdAt} />,
  },
  {
    id: 'lastActive',
    header: tc('console.tenants.lastActive'),
    cell: ({ lastActiveAt }) =>
      lastActiveAt ? <Moment at={lastActiveAt} /> : tc('console.tenants.never'),
  },
];

/** Every workspace on the platform, masked (D-198). */
export function TenantsPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage
      title={tc('console.menu.tenants')}
      lead={tc('console.tenants.lead')}
      actions={
        may(TENANTS_PERMISSION) &&
        may(CREATE_PERMISSION) && (
          <ButtonLink to={`${consoleBase}/tenants/new`}>
            {tc('console.tenantCreate.title')}
          </ButtonLink>
        )
      }
    >
      {may(TENANTS_PERMISSION) ? <Register /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Register(): ReactNode {
  const { person } = useConsole();
  const [filter, setFilter] = useState(everything);
  const search = useSettled(filter.search.trim());
  const { data, error, refetch } = useQuery(tenantsQuery(person, { ...filter, search }));
  const active = [filter.search.trim(), filter.state].filter(Boolean).length;
  // Any other filter starts again at the first page.
  const change = (next: Partial<TenantFilter>) => {
    setFilter({ ...filter, page: 1, ...next });
  };
  const clear = () => {
    setFilter({ ...everything, sort: filter.sort });
  };
  return (
    <>
      <FilterBar activeCount={active} onClear={clear}>
        <Filters filter={filter} onChange={change} />
      </FilterBar>
      <DataRegister
        label={tc('console.tenants.register')}
        rows={data?.items ?? []}
        rowKey={({ id }) => id}
        rowLabel={({ name }) => name}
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
            icon={Building2}
            title={tc(active > 0 ? 'console.tenants.noneFound' : 'console.tenants.none')}
            action={
              active > 0 && (
                <Button variant="secondary" onClick={clear}>
                  {tc('console.tenants.clear')}
                </Button>
              )
            }
          />
        }
      />
      {data && data.total > data.size && (
        <Pagination
          page={filter.page}
          pageSize={data.size}
          total={data.total}
          onPageChange={(page) => {
            setFilter({ ...filter, page });
          }}
        />
      )}
    </>
  );
}

function Filters({
  filter,
  onChange,
}: {
  filter: TenantFilter;
  onChange: (filter: Partial<TenantFilter>) => void;
}): ReactNode {
  const id = useId();
  return (
    <>
      <div className="field">
        <label className="field-label" htmlFor={`${id}-search`}>
          {tc('console.tenants.search')}
        </label>
        <input
          id={`${id}-search`}
          className="input"
          type="search"
          autoComplete="off"
          maxLength={200}
          value={filter.search}
          onChange={(event) => {
            onChange({ search: event.target.value });
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor={`${id}-state`}>
          {tc('console.tenants.state')}
        </label>
        <select
          id={`${id}-state`}
          className="select"
          value={filter.state}
          onChange={(event) => {
            onChange({ state: event.target.value });
          }}
        >
          <option value="">{tc('console.tenants.anyState')}</option>
          {STATES.map((state) => (
            <option key={state} value={state}>
              {tc(`console.tenants.state.${state}`)}
            </option>
          ))}
        </select>
      </div>
      <div className="field">
        <label className="field-label" htmlFor={`${id}-sort`}>
          {tc('console.tenants.sort')}
        </label>
        <select
          id={`${id}-sort`}
          className="select"
          value={filter.sort}
          onChange={(event) => {
            onChange({ sort: event.target.value as TenantFilter['sort'] });
          }}
        >
          <option value="name">{tc('console.tenants.sort.name')}</option>
          <option value="created">{tc('console.tenants.sort.created')}</option>
          <option value="lastActive">{tc('console.tenants.sort.lastActive')}</option>
        </select>
      </div>
    </>
  );
}
