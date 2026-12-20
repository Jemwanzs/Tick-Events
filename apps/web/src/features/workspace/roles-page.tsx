import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';

import { tw } from '../../shared/i18n/workspace';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Plus, UserCog } from '../../shared/ui/icons';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { EmptyState } from '../../shared/ui/status';
import { StatusBadge } from '../../shared/ui/status-badge';
import { nameOfRole } from './permissions';
import { rolesQuery, type Role } from './queries';
import { Unread } from './refusal';
import { useWorkspace } from './use-workspace';
import { WorkspacePage } from './workspace-page';

/** The roles a member can be given: the ten that come with every workspace, and its own. */
export function RolesPage(): ReactNode {
  const { place, workspace, may } = useWorkspace();
  // Someone without the right meets the API's own refusal, as on every page.
  const { data, error, refetch } = useQuery(rolesQuery(place));
  const base = `/workspaces/${workspace.id}/roles`;

  const columns: Column<Role>[] = [
    {
      id: 'name',
      header: tw('workspace.roles.name'),
      role: 'identifier',
      cell: (role) => <TextLink to={`${base}/${role.id}`}>{nameOfRole(role)}</TextLink>,
    },
    {
      id: 'state',
      header: tw('workspace.roles.state'),
      role: 'status',
      cell: ({ custom }) =>
        !custom ? (
          <StatusBadge tone="neutral">{tw('workspace.roles.default')}</StatusBadge>
        ) : custom.archived ? (
          <StatusBadge tone="warning">{tw('workspace.roles.archived')}</StatusBadge>
        ) : (
          <StatusBadge tone="success">{tw('workspace.roles.own')}</StatusBadge>
        ),
    },
    {
      id: 'members',
      header: tw('workspace.roles.members'),
      role: 'value',
      align: 'end',
      cell: ({ memberCount }) => tw('workspace.roles.memberCount', { count: memberCount }),
    },
    {
      id: 'permissions',
      header: tw('workspace.roles.permissions'),
      align: 'end',
      cell: ({ permissions }) =>
        tw('workspace.roles.permissionCount', { count: permissions.length }),
    },
  ];

  return (
    <WorkspacePage
      title={tw('workspace.roles.title')}
      lead={tw('workspace.roles.lead')}
      actions={
        may('tenant.roles.create') &&
        workspace.status !== 'archived' && (
          <ButtonLink to={`${base}/new`} icon={Plus}>
            {tw('workspace.roles.new')}
          </ButtonLink>
        )
      }
    >
      <DataRegister
        label={tw('workspace.roles.register')}
        rows={data?.items ?? []}
        rowKey={({ id }) => id}
        rowLabel={nameOfRole}
        columns={columns}
        error={
          !data && (
            <Unread
              error={error}
              onRetry={() => {
                void refetch();
              }}
            />
          )
        }
        empty={<EmptyState icon={UserCog} title={tw('workspace.roles.none')} />}
      />
    </WorkspacePage>
  );
}
