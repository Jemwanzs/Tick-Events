import type { ReactNode } from 'react';

import { ApiError } from '../../shared/api/client';
import { ta } from '../../shared/i18n/account';
import { InlineAlert } from '../../shared/ui/status';
import { PasskeyNotUsed } from './passkey';

/** Explains what went wrong with a passkey. Undefined when the error is about something else. */
export function passkeyAlert(error: unknown): ReactNode {
  if (error instanceof PasskeyNotUsed) {
    const exists = error.reason === 'exists';
    return (
      <InlineAlert
        tone="info"
        title={ta(exists ? 'account.passkey.exists' : 'account.passkey.notUsed')}
        announce
      >
        {ta(exists ? 'account.passkey.existsHint' : 'account.passkey.notUsedHint')}
      </InlineAlert>
    );
  }
  if (error instanceof ApiError && error.code === 'PASSKEY_REFUSED') {
    return (
      <InlineAlert tone="error" title={ta('account.passkey.refused')} announce>
        {ta('account.passkey.refusedHint')}
      </InlineAlert>
    );
  }
  return undefined;
}
