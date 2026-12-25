import { useInfiniteQuery } from '@tanstack/react-query';
import { useId, useState, type ReactNode } from 'react';

import { apiSend } from '../../shared/api/client';
import { knownText, tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Button } from '../../shared/ui/button';
import { ConfirmDialog } from '../../shared/ui/dialog';
import { Ellipsis, Mail } from '../../shared/ui/icons';
import { TextLink } from '../../shared/ui/link';
import { ActionMenu } from '../../shared/ui/menu';
import { StatusBadge, type StatusTone } from '../../shared/ui/status-badge';
import { EmptyState } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { staffInvitationsQuery, type StaffInvitation } from './queries';
import { ConsoleUnread } from './refusal';
import { rolesText } from './staff-page';
import { useChange } from './use-change';
import { useConsole } from './use-console';

export const MANAGE_PERMISSION = 'platform.staff.manage';

const tones: Record<string, StatusTone> = {
  awaiting_approval: 'info',
  pending: 'info',
  accepted: 'success',
  not_approved: 'error',
  expired: 'neutral',
  withdrawn: 'neutral',
};

/** Where an invitation stands, in words a badge can carry. */
function InvitationState({ invitation }: { invitation: StaffInvitation }): ReactNode {
  const name =
    knownText(`console.invitation.status.${invitation.status}`) ??
    tc('console.invitation.status.other');
  const badge = <StatusBadge tone={tones[invitation.status] ?? 'neutral'}>{name}</StatusBadge>;
  // Waiting for, or ended with, a request that someone decides on.
  if (invitation.requestId && ['awaiting_approval', 'not_approved'].includes(invitation.status)) {
    return (
      <span className="cluster">
        {badge}
        <TextLink to={`${consoleBase}/approvals/${invitation.requestId}`}>
          {tc('console.invitation.request')}
        </TextLink>
      </span>
    );
  }
  return badge;
}

const columns: readonly Column<StaffInvitation>[] = [
  {
    id: 'email',
    header: tc('console.staff.email'),
    role: 'identifier',
    cell: ({ email }) => email,
  },
  {
    id: 'state',
    header: tc('console.staff.state'),
    role: 'status',
    cell: (invitation) => <InvitationState invitation={invitation} />,
  },
  {
    id: 'roles',
    header: tc('console.staff.roles'),
    role: 'value',
    cell: rolesText,
  },
  {
    id: 'by',
    header: tc('console.invitation.by'),
    priority: true,
    cell: ({ invitedBy }) => invitedBy,
  },
  {
    id: 'expires',
    header: tc('console.invitation.expires'),
    cell: ({ expiresAt, status }) =>
      expiresAt && ['pending', 'expired'].includes(status) && <Moment at={expiresAt} />,
  },
];

type Step = 'resend' | 'withdraw';

/** Who was invited to the staff, newest first. Accepted ones stay as a record. */
export function StaffInvitations(): ReactNode {
  const { person } = useConsole();
  const headingId = useId();
  const { data, error, refetch, hasNextPage, fetchNextPage, isFetchingNextPage } = useInfiniteQuery(
    staffInvitationsQuery(person),
  );
  const { run, isBusy, problem, identity } = useChange();
  const [asked, setAsked] = useState<{ step: Step; invitation: StaffInvitation }>();

  const take = ({ step, invitation: { id, email } }: { step: Step; invitation: StaffInvitation }) =>
    run(
      () =>
        step === 'resend'
          ? apiSend('post', ['/api/v1/staff/invitations/{id}/resend', id])
          : apiSend('post', ['/api/v1/staff/invitations/{id}/withdraw', id]),
      () => tc(`console.invitation.${step}.done`, { email }),
    );

  return (
    <section className="stack" aria-labelledby={headingId}>
      <h2 id={headingId}>{tc('console.invitations.title')}</h2>
      {problem}
      <DataRegister
        label={tc('console.invitations.title')}
        rows={data?.pages.flatMap(({ items }) => items) ?? []}
        rowKey={({ id }) => id}
        rowLabel={({ email }) => email}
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
        action={(invitation) =>
          invitation.allowed.length > 0 && (
            <ActionMenu
              label={tc('console.invitations.actions', { email: invitation.email })}
              icon={Ellipsis}
              hideLabel
              actions={invitation.allowed
                .filter((step): step is Step => step === 'resend' || step === 'withdraw')
                .map((step) => ({
                  id: step,
                  label: tc(`console.invitation.${step}`),
                  isDanger: step === 'withdraw',
                  isDisabled: isBusy,
                }))}
              onAction={(id) => {
                setAsked({ step: id === 'resend' ? 'resend' : 'withdraw', invitation });
              }}
            />
          )
        }
        empty={<EmptyState icon={Mail} title={tc('console.invitations.none')} />}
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
            {tc('console.invitations.more')}
          </Button>
        </div>
      )}
      {asked && (
        <ConfirmDialog
          title={tc(`console.invitation.${asked.step}.title`)}
          confirmLabel={tc(`console.invitation.${asked.step}`)}
          confirmVariant={asked.step === 'withdraw' ? 'danger' : 'primary'}
          isOpen
          onOpenChange={(open) => {
            if (!open) setAsked(undefined);
          }}
          onConfirm={() => {
            void take(asked);
          }}
        >
          <p>{tc(`console.invitation.${asked.step}.lead`, { email: asked.invitation.email })}</p>
        </ConfirmDialog>
      )}
      {identity}
    </section>
  );
}
