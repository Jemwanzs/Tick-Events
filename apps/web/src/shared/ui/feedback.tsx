import type { ReactNode } from 'react';

import { messages } from '../messages';

export function Loading(): ReactNode {
  return <p role="status">{messages.loading}</p>;
}

/** What to show when the service cannot be reached: the cause, a reference and a retry. */
export function ServiceUnavailable({
  reference,
  onRetry,
}: {
  reference: string | undefined;
  onRetry: () => void;
}): ReactNode {
  return (
    <div className="stack">
      <p>{messages.unavailable.body}</p>
      {reference && (
        <p className="muted">
          {messages.unavailable.reference}: <code>{reference}</code>
        </p>
      )}
      <button type="button" className="button" onClick={onRetry}>
        {messages.unavailable.tryAgain}
      </button>
    </div>
  );
}
