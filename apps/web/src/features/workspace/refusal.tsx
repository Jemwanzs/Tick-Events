import type { ReactNode } from 'react';

import { ApiError } from '../../shared/api/client';
import { tw } from '../../shared/i18n/workspace';
import { InlineAlert } from '../../shared/ui/status';
import { Problem } from '../account/problem';
import { Waiting } from '../account/security/waiting';

const refusals = {
  NOT_ALLOWED: 'notAllowed',
  WORKSPACE_READ_ONLY: 'readOnly',
  WRONG_STATE: 'changed',
  STALE_VERSION: 'changed',
  NOT_FOUND: 'changed',
  LAST_OWNER: 'lastOwner',
  // Someone who has turned two-step sign-in off since the page was read.
  SECOND_STEP_REQUIRED: 'secondStep',
} as const;

function isRefusal(code: string): code is keyof typeof refusals {
  return code in refusals;
}

/** Why a change inside a workspace did not happen. */
export function Refusal({ error }: { error: unknown }): ReactNode {
  if (!(error instanceof ApiError) || !isRefusal(error.code)) return <Problem error={error} />;
  const reason = refusals[error.code];
  return (
    <InlineAlert tone="error" title={tw(`workspace.problems.${reason}`)} announce>
      {tw(`workspace.problems.${reason}Hint`)}
    </InlineAlert>
  );
}

/**
 * In place of what a page reads: that it is loading, or why it did not come. A refusal
 * says why, rather than offering to try again what will be refused again.
 */
export function Unread({ error, onRetry }: { error: unknown; onRetry: () => void }): ReactNode {
  if (error instanceof ApiError && isRefusal(error.code)) return <Refusal error={error} />;
  return <Waiting error={error} onRetry={onRetry} />;
}
