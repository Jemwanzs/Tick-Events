import { useState, type ReactNode } from 'react';
import * as v from 'valibot';

import { apiSend } from '../../shared/api/client';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { ta } from '../../shared/i18n/account';
import { Button } from '../../shared/ui/button';
import { ButtonLink } from '../../shared/ui/link';
import { isDeadLink, LinkPage } from './link-page';
import { NewPasswordFields } from './new-password-fields';
import { Problem, showFieldProblems, useAttempt } from './problem';
import { newPassword, repeated } from './rules';

const schema = (values: { password: string }) =>
  v.object({ password: newPassword(), repeat: repeated(values.password) });

/** Setting a forgotten password. It never signs in: that still takes the new password. */
export function ResetPasswordPage(): ReactNode {
  const [isDone, setDone] = useState(false);
  const done = {
    title: ta('account.reset.doneTitle'),
    lead: ta('account.reset.done'),
    content: <ButtonLink to="/sign-in">{ta('account.signInInstead')}</ButtonLink>,
  };
  return (
    <LinkPage kind="reset" done={isDone ? done : undefined}>
      {(token, onDead) => (
        <ResetForm
          token={token}
          onDead={onDead}
          onDone={() => {
            setDone(true);
          }}
        />
      )}
    </LinkPage>
  );
}

function ResetForm({
  token,
  onDead,
  onDone,
}: {
  token: string;
  onDead: () => void;
  onDone: () => void;
}): ReactNode {
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(schema, { password: '', repeat: '' });
  return (
    <Form
      form={form}
      onValid={({ password }) =>
        attempt(async () => {
          try {
            await apiSend('post', '/api/v1/password-resets/confirm', { token, password });
          } catch (reason) {
            if (isDeadLink(reason)) {
              onDead();
              return;
            }
            if (showFieldProblems(form, reason)) return;
            throw reason;
          }
          onDone();
        })
      }
    >
      <NewPasswordFields label={ta('account.reset.new')} />
      {error !== undefined && <Problem error={error} />}
      <Button
        type="submit"
        isPending={form.formState.isSubmitting}
        pendingLabel={ta('account.reset.sending')}
      >
        {ta('account.reset.submit')}
      </Button>
    </Form>
  );
}
