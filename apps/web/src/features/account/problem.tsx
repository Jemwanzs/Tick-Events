import { useQueryClient } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import type { FieldPath, FieldValues, UseFormReturn } from 'react-hook-form';

import { ApiError, type FieldProblem } from '../../shared/api/client';
import { t } from '../../shared/i18n';
import { ta } from '../../shared/i18n/account';
import { InlineAlert } from '../../shared/ui/status';
import { accountQuery, isSignedOut } from './account';
import { tooLong, tooShort } from './rules';

/** Every form calls a password that is being chosen `password`. */
function formField(field: string): string {
  return field === 'newPassword' ? 'password' : field;
}

function fieldText({ field, code }: FieldProblem): string {
  if (code === 'UNCHANGED') return ta('account.problems.unchanged');
  if (code === 'TOO_COMMON') return ta('account.problems.tooCommon');
  if (code === 'TOO_SHORT') return tooShort();
  if (code === 'TOO_LONG') {
    return formField(field) === 'password' ? tooLong() : t('forms.problems.tooLong', { max: 200 });
  }
  if (field === 'email') return ta('account.problems.email');
  return ta('account.problems.notValid');
}

/**
 * Shows the fields the API refused next to them. False when the error is about
 * something else, or about a field this form does not have.
 */
export function showFieldProblems<In extends FieldValues, Out extends FieldValues>(
  form: UseFormReturn<In, unknown, Out>,
  error: unknown,
): boolean {
  if (!(error instanceof ApiError) || error.fields.length === 0) return false;
  const names = Object.keys(form.getValues());
  if (!error.fields.every(({ field }) => names.includes(formField(field)))) return false;
  for (const problem of error.fields) {
    form.setError(formField(problem.field) as FieldPath<In>, {
      type: 'server',
      message: fieldText(problem),
    });
  }
  return true;
}

function waitText(seconds: number): string {
  return seconds < 60
    ? ta('account.problems.tooManySeconds', { seconds })
    : ta('account.problems.tooManyMinutes', { minutes: Math.ceil(seconds / 60) });
}

/** What went wrong, in words, for errors that no page explains better itself. */
export function Problem({
  error,
  title: knownTitle,
}: {
  error: unknown;
  /** What it means here, such as that something did not happen. */
  title?: string;
}): ReactNode {
  const { code, requestId, retryAfter } =
    error instanceof ApiError ? error : new ApiError('UNEXPECTED');
  let title = ta('account.problems.unknown');
  let hint = ta('account.problems.unknownHint');
  if (code === 'TOO_MANY_ATTEMPTS') {
    title = ta('account.problems.tooMany');
    if (retryAfter !== undefined) hint = waitText(retryAfter);
  } else if (['NETWORK', 'TIMEOUT', 'UNAVAILABLE'].includes(code)) {
    title = ta('account.problems.unreachable');
    hint = ta('account.problems.unreachableHint');
  }
  return (
    <InlineAlert tone="error" title={knownTitle ?? title} announce>
      <p>{hint}</p>
      {requestId && code !== 'TOO_MANY_ATTEMPTS' && (
        <p className="muted">{ta('account.problems.reference', { reference: requestId })}</p>
      )}
    </InlineAlert>
  );
}

/** The person chose not to go on. Nothing went wrong, so nothing is shown. */
export class Cancelled extends Error {}

/**
 * Runs a request and keeps its error for the page to show. The old error goes as
 * soon as the next attempt starts, so that the same one is read out again. If the
 * session turns out to be over, the account area finds out and asks to sign in.
 */
export function useAttempt(): {
  error: unknown;
  attempt: (work: () => Promise<void>) => Promise<void>;
} {
  const [error, setError] = useState<unknown>();
  const client = useQueryClient();
  return {
    error,
    attempt: async (work) => {
      setError(undefined);
      try {
        await work();
      } catch (reason) {
        if (reason instanceof Cancelled) return;
        if (isSignedOut(reason)) void client.invalidateQueries(accountQuery);
        setError(reason);
      }
    },
  };
}
