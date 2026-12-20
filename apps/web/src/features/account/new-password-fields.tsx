import type { ReactNode } from 'react';
import { useWatch } from 'react-hook-form';

import { PasswordField } from '../../shared/forms/fields';
import { ta } from '../../shared/i18n/account';
import { passwordRule } from './rules';

/** A new password, twice. The form calls them `password` and `repeat`. */
export function NewPasswordFields({ label }: { label: string }): ReactNode {
  const password = useWatch<{ password: string }>({ name: 'password' });
  return (
    <>
      <PasswordField
        name="password"
        label={label}
        description={passwordRule(password)}
        autoComplete="new-password"
      />
      <PasswordField
        name="repeat"
        label={ta('account.repeatPassword')}
        autoComplete="new-password"
      />
    </>
  );
}
