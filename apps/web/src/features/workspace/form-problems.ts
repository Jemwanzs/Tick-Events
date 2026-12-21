import type { FieldPath, FieldValues, UseFormReturn } from 'react-hook-form';

import { ApiError } from '../../shared/api/client';
import { t } from '../../shared/i18n';
import { tw } from '../../shared/i18n/workspace';

/** The API's own limit for the name of a workspace. */
export const LONGEST_NAME = 200;

/** The longest text each field takes, as the API says. */
export type Limits = Readonly<Record<string, number>>;

function text(field: string, code: string, limits: Limits): string {
  if (code === 'ALREADY_MEMBER') return tw('workspace.problems.alreadyMember');
  if (code === 'ALREADY_INVITED') return tw('workspace.problems.alreadyInvited');
  if (code === 'TAKEN') return tw('workspace.problems.taken');
  if (code === 'REQUIRED') return tw('workspace.problems.name');
  const max = limits[field];
  if (code === 'TOO_LONG' && max !== undefined) return t('forms.problems.tooLong', { max });
  if (field === 'email') return tw('workspace.problems.email');
  return tw('workspace.problems.notValid');
}

/** Shows what the API refused next to its fields. False if the error is about more. */
export function showProblems<In extends FieldValues, Out extends FieldValues>(
  form: UseFormReturn<In, unknown, Out>,
  error: unknown,
  limits: Limits = { name: LONGEST_NAME },
): boolean {
  if (!(error instanceof ApiError) || error.fields.length === 0) return false;
  const names = Object.keys(form.getValues());
  if (!error.fields.every(({ field }) => names.includes(field))) return false;
  for (const { field, code } of error.fields) {
    form.setError(field as FieldPath<In>, { type: 'server', message: text(field, code, limits) });
  }
  return true;
}
