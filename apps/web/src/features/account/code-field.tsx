import type { ReactNode } from 'react';

import { TextField } from '../../shared/forms/fields';
import { ta } from '../../shared/i18n/account';

/** A code from the authenticator app, or a recovery code. The form calls it `code`. */
export function CodeField(): ReactNode {
  return (
    // Recovery codes have letters, so the keyboard is not limited to digits.
    <TextField
      name="code"
      label={ta('account.code.label')}
      description={ta('account.code.hint')}
      autoComplete="one-time-code"
    />
  );
}
