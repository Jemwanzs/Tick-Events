import type { ReactNode } from 'react';

import { t, tRich } from '../i18n';
import { Button } from './button';

export function Loading(): ReactNode {
  return <p role="status">{t('loading')}</p>;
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
      <p>{t('unavailable.body')}</p>
      {reference && (
        <p className="muted">
          {tRich('unavailable.reference', {
            reference,
            code: (chunks) => <code>{chunks}</code>,
          })}
        </p>
      )}
      <Button onClick={onRetry}>{t('unavailable.tryAgain')}</Button>
    </div>
  );
}
