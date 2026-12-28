import type { ReactNode } from 'react';

import { ApiError } from '../../shared/api/client';
import { tc } from '../../shared/i18n/console';
import { InlineAlert } from '../../shared/ui/status';
import { Problem } from '../account/problem';
import { Waiting } from '../account/security/waiting';
import { NotAllowed } from './console-page';

const refusals = {
  STALE_VERSION: 'stale',
  WRONG_REQUEST_STATE: 'state',
  REQUEST_EXPIRED: 'expired',
  OWN_REQUEST: 'own',
  STILL_WAITING: 'waiting',
  TARGET_CHANGED: 'targetChanged',
  REQUEST_OPEN: 'open',
  LAST_OWNER: 'lastOwner',
  STAFF_ACCOUNT: 'staffAccount',
  IN_USE: 'inUse',
} as const;

function isRefusal(code: string): code is keyof typeof refusals {
  return code in refusals;
}

/** Why a change in the console did not happen. */
export function ConsoleRefusal({ error }: { error: unknown }): ReactNode {
  if (error instanceof ApiError && error.code === 'NOT_ALLOWED') return <NotAllowed />;
  if (!(error instanceof ApiError) || !isRefusal(error.code)) return <Problem error={error} />;
  const reason = refusals[error.code];
  return (
    <InlineAlert tone="error" title={tc(`console.problems.${reason}`)} announce>
      {tc(`console.problems.${reason}Hint`)}
    </InlineAlert>
  );
}

/** In place of what a page reads: that it is loading, or why it did not come. */
export function ConsoleUnread({
  error,
  onRetry,
}: {
  error: unknown;
  onRetry: () => void;
}): ReactNode {
  if (error instanceof ApiError && error.code === 'NOT_ALLOWED') return <NotAllowed />;
  return <Waiting error={error} onRetry={onRetry} />;
}
