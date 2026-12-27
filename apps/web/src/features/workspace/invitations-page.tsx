import { useInfiniteQuery } from '@tanstack/react-query';
import { useId, useState, type ReactNode } from 'react';

import { apiSend } from '../../shared/api/client';
import { tw } from '../../shared/i18n/workspace';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Button } from '../../shared/ui/button';
import { Ellipsis, Mail, Plus } from '../../shared/ui/icons';
import { ButtonLink } from '../../shared/ui/link';
import { ActionMenu } from '../../shared/ui/menu';
import { EmptyState } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { roleNames, State } from './names';
import { invitationsQuery, type Invitation } from './queries';
import { useQuestion } from './use-question';
import { Unread } from './refusal';
import { useWorkspace } from './use-workspace';
import { WorkspacePage } from './workspace-page';

const statuses = ['pending', 'expired', 'accepted', 'revoked'] as const;

const columns: readonly Column<Invitation>[] = [
  {
    id: 'email',
    header: tw('workspace.invitations.email'),
    role: 'identifier',
    cell: ({ email }) => email,
  },
  {
    id: 'status',
    header: tw('workspace.invitations.status'),
    role: 'status',
    cell: ({ status }) => <State of="invitation" status={status} />,
  },
  {
    id: 'roles',
    header: tw('workspace.invitations.roles'),
    role: 'value',
    cell: ({ roles }) => roleNames(roles),
  },
  {
    id: 'by',
    header: tw('workspace.invitations.by'),
    priority: true,
    cell: ({ invitedBy, fromPlatform }) =>
      fromPlatform ? tw('workspace.invitations.fromPlatform') : invitedBy,
  },
  {
    id: 'sent',
    header: tw('workspace.invitations.sent'),
    cell: ({ sentAt }) => <Moment at={sentAt} />,
  },
  {
    id: 'expires',
    header: tw('workspace.invitations.expires'),
    cell: ({ expiresAt }) => <Moment at={expiresAt} />,
  },
];

/** Who was asked to join. Accepted and withdrawn invitations stay listed as a record. */
export function InvitationsPage(): ReactNode {
  const { place, workspace, may } = useWorkspace();
  const statusId = useId();
  const [status, setStatus] = useState('');
  const { data, error, refetch, hasNextPage, fetchNextPage, isFetchingNextPage } = useInfiniteQuery(
    invitationsQuery(place, status),
  );
  const { ask, isBusy, problem, dialogs } = useQuestion(place);
  const mayInvite = may('tenant.members.invite') && workspace.status !== 'archived';
  const invite = mayInvite && (
    <ButtonLink to={`/workspaces/${workspace.id}/invitations/new`} icon={Plus}>
      {tw('workspace.people.invite')}
    </ButtonLink>
  );

  const askAbout = (kind: 'resend' | 'withdraw', { id, email }: Invitation) => {
    ask({
      title: tw(`workspace.invitation.${kind}.title`),
      text: tw(`workspace.invitation.${kind}.lead`, { email }),
      confirmLabel: tw(`workspace.invitation.${kind}`),
      isDanger: kind === 'withdraw',
      request: () =>
        kind === 'resend'
          ? apiSend('post', [
              '/api/v1/workspaces/{workspaceId}/invitations/{invitationId}/resend',
              workspace.id,
              id,
            ])
          : apiSend('delete', [
              '/api/v1/workspaces/{workspaceId}/invitations/{invitationId}',
              workspace.id,
              id,
            ]),
      done: tw(`workspace.invitation.${kind}.done`, { email }),
    });
  };

  return (
    <WorkspacePage
      title={tw('workspace.invitations.title')}
      lead={tw('workspace.invitations.lead')}
      actions={invite}
    >
      <div className="filter-bar">
        <div className="field">
          <label className="field-label" htmlFor={statusId}>
            {tw('workspace.invitations.status')}
          </label>
          <select
            id={statusId}
            className="select"
            value={status}
            onChange={(event) => {
              setStatus(event.target.value);
            }}
          >
            <option value="">{tw('workspace.invitations.any')}</option>
            {statuses.map((value) => (
              <option key={value} value={value}>
                {tw(`workspace.invitation.${value}`)}
              </option>
            ))}
          </select>
        </div>
      </div>
      {problem}
      <DataRegister
        label={tw('workspace.invitations.register')}
        rows={data?.pages.flatMap(({ items }) => items) ?? []}
        rowKey={({ id }) => id}
        rowLabel={({ email }) => email}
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
        action={(invitation) =>
          mayInvite &&
          ['pending', 'expired'].includes(invitation.status) && (
            <ActionMenu
              label={tw('workspace.invitations.actions', { email: invitation.email })}
              icon={Ellipsis}
              hideLabel
              actions={[
                { id: 'resend', label: tw('workspace.invitation.resend'), isDisabled: isBusy },
                {
                  id: 'withdraw',
                  label: tw('workspace.invitation.withdraw'),
                  isDanger: true,
                  isDisabled: isBusy,
                },
              ]}
              onAction={(id) => {
                askAbout(id === 'resend' ? 'resend' : 'withdraw', invitation);
              }}
            />
          )
        }
        empty={<EmptyState icon={Mail} title={tw('workspace.invitations.none')} />}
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
