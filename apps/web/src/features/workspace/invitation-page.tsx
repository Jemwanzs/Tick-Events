import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useNavigate } from 'react-router';

import { ApiError, apiAsk } from '../../shared/api/client';
import { currentLocale } from '../../shared/i18n';
import { tw } from '../../shared/i18n/workspace';
import { Button } from '../../shared/ui/button';
import { ButtonLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { showToast } from '../../shared/ui/toast';
import { accountQuery } from '../account/account';
import { EntryPage } from '../account/entry-page';
import { Problem, useAttempt } from '../account/problem';
import { secondStepQuery } from '../account/security/queries';
import { Waiting } from '../account/security/waiting';
import { SignOut } from '../account/sign-out';
import { useLinkToken } from '../account/use-link-token';
import { workspacesKey } from './queries';
import { SecondStepNotice } from './second-step-first';

/**
 * Where the link of an invitation leads. It opens without signing in, so that someone
 * new learns which address to register with. Joining takes the press of a button, and an
 * account with the invited address: the API refuses any other.
 */
export function InvitationPage(): ReactNode {
  const token = useLinkToken();
  const invitation = useQuery({
    queryKey: ['invitation', token],
    queryFn: () =>
      apiAsk(
        'post',
        '/api/v1/invitations/open',
        (body) => typeof body.workspaceName === 'string' && typeof body.email === 'string',
        { token },
      ),
    enabled: token !== '',
    // The link's secret leaves this page's memory with the page.
    gcTime: 0,
    retry: false,
  });
  const account = useQuery(accountQuery);

  if (
    token === '' ||
    (invitation.error instanceof ApiError && invitation.error.code === 'LINK_NOT_VALID')
  ) {
    return <DeadInvitation />;
  }
  if (!invitation.data || account.isPending) {
    return (
      <EntryPage title={tw('workspace.join.loadingTitle')}>
        <Waiting
          error={invitation.error}
          onRetry={() => {
            void invitation.refetch();
          }}
        />
      </EntryPage>
    );
  }
  const { workspaceName: name, email, expiresAt } = invitation.data;
  const date = new Intl.DateTimeFormat(currentLocale(), {
    dateStyle: 'medium',
    timeStyle: 'short',
  }).format(new Date(expiresAt));
  const signedInAs = account.data?.email;
  return (
    <EntryPage
      title={tw('workspace.join.title', { name })}
      lead={tw('workspace.join.lead', { email })}
    >
      <p className="muted">{tw('workspace.join.until', { date })}</p>
      {signedInAs === undefined ? (
        <>
          <ButtonLink to="/sign-in" state={{ from: `/invitation#${token}` }}>
            {tw('workspace.join.signIn')}
          </ButtonLink>
          <p>{tw('workspace.join.new', { email })}</p>
          <ButtonLink to="/create-account" variant="secondary">
            {tw('workspace.join.register')}
          </ButtonLink>
        </>
      ) : signedInAs.toLowerCase() === email.toLowerCase() ? (
        <Join token={token} name={name} person={account.data?.id ?? ''} />
      ) : (
        <>
          <InlineAlert tone="warning" title={tw('workspace.join.other', { email: signedInAs })}>
            {tw('workspace.join.otherHint', { invited: email })}
          </InlineAlert>
          <SignOut />
        </>
      )}
    </EntryPage>
  );
}

function DeadInvitation(): ReactNode {
  return (
    <EntryPage title={tw('workspace.join.deadTitle')} lead={tw('workspace.join.dead')}>
      <ButtonLink to="/workspaces" variant="secondary">
        {tw('workspace.closed.back')}
      </ButtonLink>
    </EntryPage>
  );
}

function Join({ token, name, person }: { token: string; name: string; person: string }): ReactNode {
  const client = useQueryClient();
  const navigate = useNavigate();
  const { error, attempt } = useAttempt();
  const [isPending, setPending] = useState(false);
  const own = useQuery({ ...secondStepQuery(person), enabled: person !== '' });
  const code = error instanceof ApiError ? error.code : undefined;

  // Every workspace requires it (D-288). The link still works once it is on.
  if (own.data?.enabled === false) return <SecondStepNotice />;

  // Withdrawn or used since this page opened.
  if (code === 'LINK_NOT_VALID') {
    return (
      <InlineAlert tone="warning" title={tw('workspace.join.deadTitle')} announce>
        {tw('workspace.join.dead')}
      </InlineAlert>
    );
  }
  return (
    <>
      {code === 'ALREADY_MEMBER' ? (
        <InlineAlert
          tone="info"
          title={tw('workspace.join.member')}
          announce
          action={
            <ButtonLink to="/workspaces" variant="secondary">
              {tw('workspace.closed.back')}
            </ButtonLink>
          }
        />
      ) : code === 'SECOND_STEP_REQUIRED' ? (
        <SecondStepNotice announce />
      ) : code === 'STAFF_ACCOUNT' ? (
        <InlineAlert tone="error" title={tw('workspace.join.staff')} announce>
          {tw('workspace.join.staffHint')}
        </InlineAlert>
      ) : (
        error !== undefined && <Problem error={error} />
      )}
      <Button
        isPending={isPending}
        pendingLabel={tw('workspace.join.sending')}
        onClick={() => {
          setPending(true);
          void attempt(async () => {
            try {
              const { workspaceId } = await apiAsk(
                'post',
                '/api/v1/invitations/accept',
                (body) => typeof body.workspaceId === 'string',
                { token },
              );
              void client.invalidateQueries({ queryKey: workspacesKey(person) });
              showToast(tw('workspace.join.done', { name }), 'success');
              await navigate(`/workspaces/${workspaceId}`, { replace: true });
            } finally {
              setPending(false);
            }
          });
        }}
      >
        {tw('workspace.join.submit')}
      </Button>
    </>
  );
}
