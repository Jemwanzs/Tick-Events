import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';

import { tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Plus, Users } from '../../shared/ui/icons';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { StatusBadge } from '../../shared/ui/status-badge';
import { EmptyState } from '../../shared/ui/status';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed, staffRoleName } from './console-page';
import { staffMembersQuery, type StaffMember } from './queries';
import { ConsoleUnread } from './refusal';
import { MANAGE_PERMISSION, StaffInvitations } from './staff-invitations';
import { useConsole } from './use-console';

export const STAFF_PERMISSION = 'platform.staff.read';

/** The roles in words, or that none is left. */
export function rolesText({ roles }: Pick<StaffMember, 'roles'>): string {
  return roles.length === 0 ? tc('console.staff.noRole') : roles.map(staffRoleName).join(', ');
}

/** Whether the account can work now, in words a badge can carry. */
export function MemberState({ member }: { member: StaffMember }): ReactNode {
  if (!member.active) return <StatusBadge tone="error">{tc('console.staff.disabled')}</StatusBadge>;
  if (member.suspended) {
    return <StatusBadge tone="warning">{tc('console.staff.suspended')}</StatusBadge>;
  }
  if (member.roles.length === 0) {
    return <StatusBadge tone="neutral">{tc('console.staff.former')}</StatusBadge>;
  }
  return <StatusBadge tone="success">{tc('console.staff.active')}</StatusBadge>;
}

const columns: readonly Column<StaffMember>[] = [
  {
    id: 'name',
    header: tc('console.staff.name'),
    role: 'identifier',
    cell: (member) => <TextLink to={`${consoleBase}/staff/${member.id}`}>{member.name}</TextLink>,
  },
  {
    id: 'state',
    header: tc('console.staff.state'),
    role: 'status',
    cell: (member) => <MemberState member={member} />,
  },
  {
    id: 'roles',
    header: tc('console.staff.roles'),
    priority: true,
    cell: rolesText,
  },
  {
    id: 'email',
    header: tc('console.staff.email'),
    cell: ({ email }) => email,
  },
];

/** Everyone who runs Tick'Events, with their roles, and who was invited. */
export function StaffPage(): ReactNode {
  const { may, person } = useConsole();
  const allowed = may(STAFF_PERMISSION);
  const { data, error, refetch } = useQuery({ ...staffMembersQuery(person), enabled: allowed });
  const invite = allowed && may(MANAGE_PERMISSION) && (
    <ButtonLink to={`${consoleBase}/staff/invite`} icon={Plus}>
      {tc('console.invite.title')}
    </ButtonLink>
  );
  return (
    <ConsolePage title={tc('console.menu.staff')} lead={tc('console.staff.lead')} actions={invite}>
      {allowed ? (
        <>
          <DataRegister
            label={tc('console.staff.register')}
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
            empty={<EmptyState icon={Users} title={tc('console.staff.none')} />}
          />
          <StaffInvitations />
        </>
      ) : (
        <NotAllowed />
      )}
    </ConsolePage>
  );
}
