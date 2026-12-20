import { useState, type ReactNode } from 'react';

import { apiSend } from '../../shared/api/client';
import { ta } from '../../shared/i18n/account';
import { Button } from '../../shared/ui/button';
import { Problem, useAttempt } from './problem';

/** Signs out of this browser, and says so only when the API has done it. */
export function SignOut(): ReactNode {
  const [isPending, setPending] = useState(false);
  const { error, attempt } = useAttempt();
  return (
    <div className="stack">
      <Button
        variant="secondary"
        isPending={isPending}
        pendingLabel={ta('account.signOut.sending')}
        onClick={() => {
          setPending(true);
          void attempt(async () => {
            try {
              await apiSend('delete', '/api/v1/sessions/current');
              // A full load leaves nothing of the person in this page's memory.
              window.location.assign('/sign-in');
            } catch (reason) {
              setPending(false);
              throw reason;
            }
          });
        }}
      >
        {ta('account.signOut')}
      </Button>
      {error !== undefined && <Problem error={error} title={ta('account.signOut.failed')} />}
    </div>
  );
}
