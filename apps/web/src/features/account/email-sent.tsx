import { useState, type ReactNode } from 'react';

import { ta } from '../../shared/i18n/account';
import { Button } from '../../shared/ui/button';
import { InlineAlert } from '../../shared/ui/status';
import { Problem, useAttempt } from './problem';

/** What to do while waiting for a message. */
export function EmailSent({
  onAgain,
  onOtherAddress,
}: {
  /** Asks for the message once more. */
  onAgain: () => Promise<void>;
  onOtherAddress: () => void;
}): ReactNode {
  const [state, setState] = useState<'idle' | 'sending' | 'asked'>('idle');
  const { error, attempt } = useAttempt();

  return (
    <div className="stack">
      <p>{ta('account.sent.hint')}</p>
      {error !== undefined && <Problem error={error} />}
      {state === 'asked' && (
        <InlineAlert tone="success" title={ta('account.sent.askedAgain')} announce />
      )}
      <Button
        variant="secondary"
        isPending={state === 'sending'}
        pendingLabel={ta('account.sent.sending')}
        onClick={() => {
          setState('sending');
          void attempt(async () => {
            try {
              await onAgain();
              setState('asked');
            } catch (reason) {
              setState('idle');
              throw reason;
            }
          });
        }}
      >
        {ta('account.sent.again')}
      </Button>
      <Button variant="quiet" onClick={onOtherAddress}>
        {ta('account.sent.otherAddress')}
      </Button>
    </div>
  );
}
