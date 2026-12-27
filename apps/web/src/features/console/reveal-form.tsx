import type { ReactNode } from 'react';
import * as v from 'valibot';

import { TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { tc } from '../../shared/i18n/console';
import { Button } from '../../shared/ui/button';
import { useAttempt } from '../account/problem';
import { ConsoleRefusal } from './refusal';

/** Showing a masked address in full, for a recorded reason. */
export const REVEAL_PERMISSION = 'platform.users.reveal';

/** The API's own limit for a reason. */
const LONGEST_REASON = 1000;

const reasonSchema = v.object({
  reason: v.pipe(
    v.string(),
    v.trim(),
    v.minLength(1, tc('console.tenant.problems.reason')),
    v.maxLength(LONGEST_REASON, tc('console.tenant.problems.tooLong')),
  ),
});

/**
 * Asks why a masked address is needed, then shows it. The API records the reason and
 * counts the request against the caller's limit; the address is never kept.
 */
export function RevealForm({
  lead,
  hint,
  reveal,
  onRevealed,
}: {
  lead: string;
  hint: string;
  reveal: (reason: string) => Promise<string>;
  onRevealed: (email: string) => void;
}): ReactNode {
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(reasonSchema, { reason: '' });
  return (
    <Form
      form={form}
      onValid={({ reason }) =>
        attempt(async () => {
          onRevealed(await reveal(reason));
        })
      }
    >
      <p>{lead}</p>
      <TextField
        name="reason"
        label={tc('console.tenant.reason')}
        description={hint}
        autoComplete="off"
      />
      {error !== undefined && <ConsoleRefusal error={error} />}
      <div>
        <Button
          type="submit"
          isPending={form.formState.isSubmitting}
          pendingLabel={tc('console.tenant.revealing')}
        >
          {tc('console.tenant.revealSubmit')}
        </Button>
      </div>
    </Form>
  );
}
