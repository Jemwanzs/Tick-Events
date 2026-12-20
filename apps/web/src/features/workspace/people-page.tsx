import { useInfiniteQuery, useQuery } from '@tanstack/react-query';
import { useEffect, useId, useState, type ReactNode } from 'react';

import { apiSend } from '../../shared/api/client';
import { tw } from '../../shared/i18n/workspace';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { FilterBar } from '../../shared/register/filter-bar';
import { Button } from '../../shared/ui/button';
import { Ellipsis, Plus, Users } from '../../shared/ui/icons';
import { ButtonLink } from '../../shared/ui/link';
import { ActionMenu, type MenuAction } from '../../shared/ui/menu';
import { EmptyState } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { Waiting } from '../account/security/waiting';
import { roleName, roleNames, State } from './names';
import {
  membersQuery,
  rolesQuery,
  workspacesQuery,
  type Member,
  type MemberFilter,
} from './queries';
import { useQuestion, type Question } from './use-question';
import { useWorkspace } from './use-workspace';
import { WorkspacePage } from './workspace-page';

const everyone: MemberFilter = { search: '', status: '', role: '', sort: 'name' };

/** Waits until typing pauses, so that not every letter is a request. */
function useSettled(value: string): string {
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

/** Everyone who belongs to the workspace, and what can be done about one of them. */
export function PeoplePage(): ReactNode {
  const { place, workspace, may } = useWorkspace();
  const [filter, setFilter] = useState(everyone);
  const search = useSettled(filter.search.trim());
  const { data, error, refetch, hasNextPage, fetchNextPage, isFetchingNextPage } = useInfiniteQuery(
    membersQuery(place, { ...filter, search }),
  );
  const { ask, isBusy, problem, dialogs } = useQuestion(place);
  const actionsFor = useMemberActions();
  const active = [filter.search.trim(), filter.status, filter.role].filter(Boolean).length;
  const clear = () => {
    setFilter({ ...everyone, sort: filter.sort });
  };

  const columns: Column<Member>[] = [
    {
      id: 'name',
      header: tw('workspace.people.name'),
      role: 'identifier',
      cell: ({ membershipId, name }) =>
        membershipId === workspace.membershipId ? tw('workspace.people.you', { name }) : name,
    },
    {
      id: 'status',
      header: tw('workspace.people.status'),
      role: 'status',
      cell: ({ status }) => <State of="member" status={status} />,
    },
    {
      id: 'roles',
      header: tw('workspace.people.roles'),
      role: 'value',
      cell: ({ roles }) => roleNames(roles),
    },
    { id: 'email', header: tw('workspace.people.email'), cell: ({ email }) => email },
    ...(may('tenant.security.read')
      ? [
          {
            id: 'secondStep',
            header: tw('workspace.people.secondStep'),
            cell: ({ secondStep }: Member) =>
              typeof secondStep !== 'boolean'
                ? tw('workspace.people.unknown')
                : tw(
                    secondStep ? 'workspace.people.secondStepOn' : 'workspace.people.secondStepOff',
                  ),
          },
        ]
      : []),
    {
      id: 'joined',
      header: tw('workspace.people.joined'),
      cell: ({ joinedAt }) => <Moment at={joinedAt} />,
    },
    {
      id: 'lastActive',
      header: tw('workspace.people.lastActive'),
      cell: ({ lastActiveAt }) =>
        lastActiveAt ? <Moment at={lastActiveAt} /> : tw('workspace.people.never'),
    },
  ];

  return (
    <WorkspacePage
      title={tw('workspace.people.title')}
      lead={tw('workspace.people.lead')}
      actions={
        may('tenant.members.invite') &&
        workspace.status !== 'archived' && (
          <ButtonLink to={`/workspaces/${workspace.id}/invitations/new`} icon={Plus}>
            {tw('workspace.people.invite')}
          </ButtonLink>
        )
      }
    >
      <FilterBar activeCount={active} onClear={clear}>
        <Filters filter={filter} onChange={setFilter} />
      </FilterBar>
      {problem}
      <DataRegister
        label={tw('workspace.people.register')}
        rows={data?.pages.flatMap(({ items }) => items) ?? []}
        rowKey={({ membershipId }) => membershipId}
        rowLabel={({ name }) => name}
        columns={columns}
        error={
          !data && (
            <Waiting
              error={error}
              onRetry={() => {
                void refetch();
              }}
            />
          )
        }
        action={(member) => {
          const actions = actionsFor(member);
          if (actions.length === 0) return null;
          return (
            <ActionMenu
              label={tw('workspace.people.actions', { name: member.name })}
              icon={Ellipsis}
              hideLabel
              actions={actions.map((action) => ({ ...action, isDisabled: isBusy }))}
              onAction={(id) => {
                const question = actions.find((action) => action.id === id)?.question;
                if (question) ask(question);
              }}
            />
          );
        }}
        empty={
          <EmptyState
            icon={Users}
            title={tw('workspace.people.none')}
            action={
              active > 0 && (
                <Button variant="secondary" onClick={clear}>
                  {tw('workspace.people.clear')}
                </Button>
              )
            }
          />
        }
      />
      {hasNextPage && (
        <Button
          variant="secondary"
          isPending={isFetchingNextPage}
          onClick={() => {
            void fetchNextPage();
          }}
        >
          {tw('workspace.people.more')}
        </Button>
      )}
      {dialogs}
    </WorkspacePage>
  );
}

function Filters({
  filter,
  onChange,
}: {
  filter: MemberFilter;
  onChange: (filter: MemberFilter) => void;
}): ReactNode {
  const { place, may } = useWorkspace();
  const id = useId();
  const roles = useQuery({ ...rolesQuery(place), enabled: may('tenant.roles.read') });
  const select = (name: 'status' | 'role' | 'sort', label: string, options: [string, string][]) => (
    <div className="field">
      <label className="field-label" htmlFor={`${id}-${name}`}>
        {label}
      </label>
      <select
        id={`${id}-${name}`}
        className="select"
        value={filter[name]}
        onChange={(event) => {
          onChange({ ...filter, [name]: event.target.value });
        }}
      >
        {options.map(([value, text]) => (
          <option key={value} value={value}>
            {text}
          </option>
        ))}
      </select>
    </div>
  );
  return (
    <>
      <div className="field">
        <label className="field-label" htmlFor={`${id}-search`}>
          {tw('workspace.people.search')}
        </label>
        <input
          id={`${id}-search`}
          className="input"
          type="search"
          autoComplete="off"
          value={filter.search}
          onChange={(event) => {
            onChange({ ...filter, search: event.target.value });
          }}
        />
      </div>
      {select('status', tw('workspace.people.status'), [
        ['', tw('workspace.people.statusHere')],
        ['active', tw('workspace.member.active')],
        ['suspended', tw('workspace.member.suspended')],
        ['ended', tw('workspace.member.ended')],
      ])}
      {roles.data &&
        select('role', tw('workspace.people.role'), [
          ['', tw('workspace.people.anyRole')],
          ...roles.data.items.map((role): [string, string] => [
            role.id,
            roleName({ id: role.id, ...(role.custom ? { name: role.custom.name } : {}) }),
          ]),
        ])}
      {select('sort', tw('workspace.people.sort'), [
        ['name', tw('workspace.people.sort.name')],
        ['joined', tw('workspace.people.sort.joined')],
        ['lastActive', tw('workspace.people.sort.lastActive')],
      ])}
    </>
  );
}

/**
 * What this person can do about a member. Left out is what the API would always refuse:
 * acting on oneself, on an owner, or on an administrator without being an owner (D-168).
 */
function useMemberActions(): (member: Member) => (MenuAction & { question: Question })[] {
  const { place, workspace, may } = useWorkspace();
  const { data } = useQuery(workspacesQuery(place.person));
  const own = data?.items.find(({ id }) => id === workspace.id)?.roles ?? [];
  const isOwner = own.some(({ id }) => id === 'owner');

  return (member) => {
    const has = (role: string) => member.roles.some(({ id }) => id === role);
    if (
      workspace.status === 'archived' ||
      member.status === 'ended' ||
      member.membershipId === workspace.membershipId ||
      has('owner') ||
      (has('administrator') && !isOwner)
    ) {
      return [];
    }
    const path = [workspace.id, member.membershipId] as const;
    const { name } = member;
    const action = (
      id: 'suspend' | 'restore' | 'remove' | 'signOut',
      request: Question['request'],
      isDanger = false,
    ) => ({
      id,
      label: tw(`workspace.member.${id}`),
      isDanger,
      question: {
        title: tw(`workspace.member.${id}.title`, { name }),
        text: tw(`workspace.member.${id}.lead`),
        confirmLabel: tw(`workspace.member.${id}`),
        isDanger,
        asksReason: id === 'suspend' || id === 'remove',
        request,
        done: tw(`workspace.member.${id}.done`, { name }),
      },
    });
    const isActive = member.status === 'active';
    return [
      ...(may('tenant.members.suspend')
        ? [
            ...(isActive
              ? [
                  action('signOut', () =>
                    apiSend('post', [
                      '/api/v1/workspaces/{workspaceId}/members/{membershipId}/sign-out',
                      ...path,
                    ]),
                  ),
                  action(
                    'suspend',
                    (reason) =>
                      apiSend(
                        'post',
                        [
                          '/api/v1/workspaces/{workspaceId}/members/{membershipId}/suspend',
                          ...path,
                        ],
                        { reason },
                      ),
                    true,
                  ),
                ]
              : [
                  action('restore', () =>
                    apiSend('post', [
                      '/api/v1/workspaces/{workspaceId}/members/{membershipId}/restore',
                      ...path,
                    ]),
                  ),
                ]),
          ]
        : []),
      ...(may('tenant.members.revoke')
        ? [
            action(
              'remove',
              (reason) =>
                apiSend(
                  'post',
                  ['/api/v1/workspaces/{workspaceId}/members/{membershipId}/remove', ...path],
                  { reason },
                ),
              true,
            ),
          ]
        : []),
    ];
  };
}
