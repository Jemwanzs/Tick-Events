import { useQueryClient } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';

import { apiSend } from '../../../shared/api/client';
import { ta } from '../../../shared/i18n/account';
import { Button } from '../../../shared/ui/button';
import { ButtonLink } from '../../../shared/ui/link';
import { accountQuery } from '../account';
import { useAccount } from '../account-area';
import { isDeadLink } from '../link-page';
import { Problem, useAttempt } from '../problem';
import { useLinkToken } from '../use-link-token';
import { Subpage } from './subpage';

/** Where the link sent to a new address leads. The API takes it only from its person. */
export function ConfirmNewEmailPage(): ReactNode {
  const { email } = useAccount();
  const client = useQueryClient();
  const token = useLinkToken();
  const [dead, setDead] = useState<string>();
  const [used, setUsed] = useState<string>();
  const [isPending, setPending] = useState(false);
  const { error, attempt } = useAttempt();

  if (token !== '' && token === used) {
    return (
      <Subpage
        title={ta('account.newEmail.doneTitle')}
        lead={ta('account.newEmail.done', { email })}
      >
        <ButtonLink to="/account/security">{ta('account.security.back')}</ButtonLink>
      </Subpage>
    );
  }
  if (token === '' || token === dead) {
    return (
      <Subpage title={ta('account.link.deadTitle')} lead={ta('account.newEmail.dead', { email })}>
        <ButtonLink to="/account/security/email">{ta('account.newEmail.again')}</ButtonLink>
      </Subpage>
    );
  }

  const confirm = async () => {
    try {
      await apiSend('post', '/api/v1/account/email/confirm', { token });
    } catch (reason) {
      if (!isDeadLink(reason)) throw reason;
      setDead(token);
      return;
    }
    // So that the next text names the new address.
    await client.invalidateQueries(accountQuery);
    setUsed(token);
  };
  return (
    <Subpage
      title={ta('account.newEmail.confirmTitle')}
      lead={ta('account.newEmail.confirmLead', { email })}
    >
      {error !== undefined && <Problem error={error} />}
      <Button
        isPending={isPending}
        pendingLabel={ta('account.confirm.sending')}
        onClick={() => {
          setPending(true);
          void attempt(confirm).finally(() => {
            setPending(false);
          });
        }}
      >
        {ta('account.newEmail.confirm')}
      </Button>
    </Subpage>
  );
}
