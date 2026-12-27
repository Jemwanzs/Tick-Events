import { useQuery } from '@tanstack/react-query';
import { useId, useState, type ReactNode } from 'react';

import { knownText, tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { FilterBar } from '../../shared/register/filter-bar';
import { Pagination } from '../../shared/register/pagination';
import { Button } from '../../shared/ui/button';
import { UserCog } from '../../shared/ui/icons';
import { TextLink } from '../../shared/ui/link';
import { StatusBadge } from '../../shared/ui/status-badge';
import { EmptyState } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { peopleQuery, type PersonFilter, type PersonSummary } from './queries';
import { ConsoleUnread } from './refusal';
import { useSettled } from './tenants-page';
import { useConsole } from './use-console';

export const PEOPLE_PERMISSION = 'platform.users.read';

/** An account's own state (D-292), which says nothing of its workspace memberships. */
const STATES = ['active', 'restricted'] as const;

export function PersonState({ state }: { state: string }): ReactNode {
  return (
    <StatusBadge
      tone={state === 'active' ? 'success' : state === 'restricted' ? 'warning' : 'neutral'}
    >
      {knownText(`console.people.state.${state}`) ?? tc('console.people.state.other')}
    </StatusBadge>
  );
}

const everything: PersonFilter = { search: '', state: '', staff: '', sort: 'name', page: 1 };

const columns: readonly Column<PersonSummary>[] = [
  {
    id: 'name',
    header: tc('console.people.name'),
    role: 'identifier',
    cell: (person) => (
      <span className="grid">
        <TextLink to={`${consoleBase}/people/${person.id}`}>{person.name}</TextLink>
        <span className="muted">{person.email}</span>
      </span>
    ),
  },
  {
    id: 'state',
    header: tc('console.people.state'),
    role: 'status',
    cell: ({ state, staff }) => (
      <span className="cluster">
        <PersonState state={state} />
        {staff && <StatusBadge tone="info">{tc('console.people.staff')}</StatusBadge>}
      </span>
    ),
  },
  {
    id: 'memberships',
    header: tc('console.people.memberships'),
    align: 'end',
    priority: true,
    cell: ({ memberships }) => memberships,
  },
  {
    id: 'registered',
    header: tc('console.people.registered'),
    cell: ({ registeredAt }) => <Moment at={registeredAt} />,
  },
  {
    id: 'lastActive',
    header: tc('console.people.lastActive'),
    cell: ({ lastActiveAt }) =>
      lastActiveAt ? <Moment at={lastActiveAt} /> : tc('console.people.never'),
  },
];

/** Every account on the platform, masked (D-292). */
export function PeoplePage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.menu.people')} lead={tc('console.people.lead')}>
      {may(PEOPLE_PERMISSION) ? <Register /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Register(): ReactNode {
  const { person } = useConsole();
  const [filter, setFilter] = useState(everything);
  const search = useSettled(filter.search.trim());
  const { data, error, refetch } = useQuery(peopleQuery(person, { ...filter, search }));
  const active = [filter.search.trim(), filter.state, filter.staff].filter(Boolean).length;
  // Any other filter starts again at the first page.
  const change = (next: Partial<PersonFilter>) => {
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
        label={tc('console.people.register')}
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
            icon={UserCog}
            title={tc(active > 0 ? 'console.people.noneFound' : 'console.people.none')}
            action={
              active > 0 && (
                <Button variant="secondary" onClick={clear}>
                  {tc('console.people.clear')}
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
  filter: PersonFilter;
  onChange: (filter: Partial<PersonFilter>) => void;
}): ReactNode {
  const id = useId();
  return (
    <>
      <div className="field">
        <label className="field-label" htmlFor={`${id}-search`}>
          {tc('console.people.search')}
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
          {tc('console.people.state')}
        </label>
        <select
          id={`${id}-state`}
          className="select"
          value={filter.state}
          onChange={(event) => {
            onChange({ state: event.target.value });
          }}
        >
          <option value="">{tc('console.people.anyState')}</option>
          {STATES.map((state) => (
            <option key={state} value={state}>
              {tc(`console.people.state.${state}`)}
            </option>
          ))}
        </select>
      </div>
      <div className="field">
        <label className="field-label" htmlFor={`${id}-kind`}>
          {tc('console.people.kind')}
        </label>
        <select
          id={`${id}-kind`}
          className="select"
          value={filter.staff}
          onChange={(event) => {
            onChange({ staff: event.target.value as PersonFilter['staff'] });
          }}
        >
          <option value="">{tc('console.people.kind.any')}</option>
          <option value="true">{tc('console.people.kind.staff')}</option>
          <option value="false">{tc('console.people.kind.others')}</option>
        </select>
      </div>
      <div className="field">
        <label className="field-label" htmlFor={`${id}-sort`}>
          {tc('console.people.sort')}
        </label>
        <select
          id={`${id}-sort`}
          className="select"
          value={filter.sort}
          onChange={(event) => {
            onChange({ sort: event.target.value as PersonFilter['sort'] });
          }}
        >
          <option value="name">{tc('console.people.sort.name')}</option>
          <option value="registered">{tc('console.people.sort.registered')}</option>
          <option value="lastActive">{tc('console.people.sort.lastActive')}</option>
        </select>
      </div>
    </>
  );
}
