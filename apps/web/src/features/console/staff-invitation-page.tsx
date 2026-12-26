import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useNavigate } from 'react-router';

import { ApiError, apiAsk, apiSend } from '../../shared/api/client';
import { currentLocale } from '../../shared/i18n';
import { tc } from '../../shared/i18n/console';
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
import { consoleBase } from './console-area';
import { staffRoleName } from './console-page';

/**
 * Where the link of a staff invitation leads (D-192). It opens without signing in, so
 * that the person learns which address to sign in with. Joining takes the press of a
 * button, on an account with the invited address, confirmed, with two-step sign-in, that
 * never belonged to a workspace: the API refuses any other.
 */
export function StaffInvitationPage(): ReactNode {
  const token = useLinkToken();
  const invitation = useQuery({
    queryKey: ['staff-invitation', token],
    queryFn: () =>
      apiAsk(
        'post',
        '/api/v1/staff-invitations/open',
        (body) => typeof body.email === 'string' && Array.isArray(body.roles),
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
      <EntryPage title={tc('console.join.loadingTitle')}>
        <Waiting
          error={invitation.error}
          onRetry={() => {
            void invitation.refetch();
          }}
        />
      </EntryPage>
    );
  }
  const { email, roles, expiresAt } = invitation.data;
  const date = new Intl.DateTimeFormat(currentLocale(), {
    dateStyle: 'medium',
    timeStyle: 'short',
  }).format(new Date(expiresAt));
  const signedInAs = account.data?.email;
  return (
    <EntryPage
      title={tc('console.join.title')}
      lead={tc('console.join.lead', { email, roles: roles.map(staffRoleName).join(', ') })}
    >
      <p className="muted">{tc('console.join.until', { date })}</p>
      {signedInAs === undefined ? (
        <>
          <p>{tc('console.join.signInFirst', { email })}</p>
          <ButtonLink to="/sign-in" state={{ from: `/staff-invitation#${token}` }}>
            {tc('console.join.signIn')}
          </ButtonLink>
          <p>{tc('console.join.new', { email })}</p>
          <ButtonLink to="/create-account" variant="secondary">
            {tc('console.join.register')}
          </ButtonLink>
        </>
      ) : signedInAs.toLowerCase() === email.toLowerCase() ? (
        <Join token={token} person={account.data?.id ?? ''} />
      ) : (
        <>
          <InlineAlert tone="warning" title={tc('console.join.other', { email: signedInAs })}>
            {tc('console.join.otherHint', { invited: email })}
          </InlineAlert>
          <SignOut />
        </>
      )}
    </EntryPage>
  );
}

function DeadInvitation(): ReactNode {
  return (
    <EntryPage title={tc('console.join.deadTitle')} lead={tc('console.join.dead')}>
      <ButtonLink to="/" variant="secondary">
        {tc('console.join.home')}
      </ButtonLink>
    </EntryPage>
  );
}

function SecondStepFirst({ announce = false }: { announce?: boolean }): ReactNode {
  return (
    <InlineAlert
      tone="info"
      title={tc('console.join.secondStep')}
      announce={announce}
      action={
        <ButtonLink to="/account/security/two-step">{tc('console.join.secondStepOpen')}</ButtonLink>
      }
    >
      {tc('console.join.secondStepHint')}
    </InlineAlert>
  );
}

function Join({ token, person }: { token: string; person: string }): ReactNode {
  const client = useQueryClient();
  const navigate = useNavigate();
  const { error, attempt } = useAttempt();
  const [isPending, setPending] = useState(false);
  const own = useQuery({ ...secondStepQuery(person), enabled: person !== '' });
  const code = error instanceof ApiError ? error.code : undefined;

  // Staff always use two-step sign-in. The link still works once it is on.
  if (own.data?.enabled === false) return <SecondStepFirst />;

  // Withdrawn or used since this page opened.
  if (code === 'LINK_NOT_VALID') {
    return (
      <InlineAlert tone="warning" title={tc('console.join.deadTitle')} announce>
        {tc('console.join.dead')}
      </InlineAlert>
    );
  }
  return (
    <>
      {code === 'SECOND_STEP_REQUIRED' ? (
        <SecondStepFirst announce />
      ) : code === 'WORKSPACE_ACCOUNT' ? (
        <InlineAlert tone="error" title={tc('console.join.workspace')} announce>
          {tc('console.join.workspaceHint')}
        </InlineAlert>
      ) : code === 'STAFF_ACCOUNT' ? (
        <InlineAlert
          tone="info"
          title={tc('console.join.staff')}
          announce
          action={<ButtonLink to={consoleBase}>{tc('console.join.open')}</ButtonLink>}
        />
      ) : (
        error !== undefined && <Problem error={error} />
      )}
      <p>{tc('console.join.signedOut')}</p>
      <div>
        <Button
          isPending={isPending}
          pendingLabel={tc('console.join.sending')}
          onClick={() => {
            setPending(true);
            void attempt(async () => {
              try {
                await apiSend('post', '/api/v1/staff-invitations/accept', { token });
                // Now a staff account. The link's own query is not asked again.
                await client.invalidateQueries({ queryKey: accountQuery.queryKey });
                showToast(tc('console.join.done'), 'success');
                await navigate(consoleBase, { replace: true });
              } finally {
                setPending(false);
              }
            });
          }}
        >
          {tc('console.join.submit')}
        </Button>
      </div>
    </>
  );
}
