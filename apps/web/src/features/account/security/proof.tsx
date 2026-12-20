import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import * as v from 'valibot';

import { ApiError } from '../../../shared/api/client';
import { PasswordField } from '../../../shared/forms/fields';
import { ta } from '../../../shared/i18n/account';
import { useAccount } from '../account-area';
import { CodeField } from '../code-field';
import { anyCode, existingPassword } from '../rules';
import { secondStepQuery } from './queries';

/** What someone gives to show that they are still the person who signed in. */
export const noProof = { currentPassword: '', code: '' };

type SetError = (name: keyof typeof noProof, error: { type: string; message: string }) => void;

/**
 * The part of a form that asks for the password, and for a code from people with
 * two-step sign-in.
 */
export function useProof() {
  const { id } = useAccount();
  const { data, refetch } = useQuery(secondStepQuery(id));
  const asksCode = data?.enabled ?? false;
  return {
    asksCode,
    rules: { currentPassword: existingPassword(), code: asksCode ? anyCode() : v.string() },
    /** Puts a refusal next to its field. False when the error is about something else. */
    showRefusal: async (setError: SetError, error: unknown): Promise<boolean> => {
      const refuse = (name: keyof typeof noProof, message: string) => {
        setError(name, { type: 'server', message });
        return true;
      };
      switch (error instanceof ApiError ? error.code : undefined) {
        case 'WRONG_CREDENTIALS':
          return refuse('currentPassword', ta('account.problems.wrongPassword'));
        case 'WRONG_CODE':
          return refuse('code', ta('account.problems.wrongCode'));
        case 'SECOND_STEP_NEEDED':
          // Turned on elsewhere since this page opened. Brings the field.
          await refetch();
          return refuse('code', ta('account.problems.code'));
        default:
          return false;
      }
    },
  };
}

export function ProofFields({ asksCode }: { asksCode: boolean }): ReactNode {
  return (
    <>
      <PasswordField
        name="currentPassword"
        label={ta('account.currentPassword')}
        autoComplete="current-password"
      />
      {asksCode && <CodeField />}
    </>
  );
}
