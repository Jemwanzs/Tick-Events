import { useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useNavigate } from 'react-router';
import * as v from 'valibot';

import { ApiError, apiSend } from '../../shared/api/client';
import { PasswordField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { ta } from '../../shared/i18n/account';
import { Button } from '../../shared/ui/button';
import { TextLink } from '../../shared/ui/link';
import { accountQuery } from './account';
import { isDeadLink, LinkPage } from './link-page';
import { Problem, useAttempt } from './problem';
import { existingPassword } from './rules';

export function ConfirmEmailPage(): ReactNode {
  return (
    <LinkPage kind="confirm">
      {(token, onDead) => <ConfirmForm token={token} onDead={onDead} />}
    </LinkPage>
  );
}

function ConfirmForm({ token, onDead }: { token: string; onDead: () => void }): ReactNode {
  const navigate = useNavigate();
  const client = useQueryClient();
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(v.object({ password: existingPassword() }), { password: '' });
  return (
    <Form
      form={form}
      onValid={({ password }) =>
        attempt(async () => {
          try {
            await apiSend('post', '/api/v1/email-verifications/confirm', { token, password });
          } catch (reason) {
            if (isDeadLink(reason)) {
              onDead();
              return;
            }
            if (reason instanceof ApiError && reason.code === 'WRONG_CREDENTIALS') {
              form.setError('password', { type: 'server', message: ta('account.confirm.wrong') });
              return;
            }
            throw reason;
          }
          // Someone else may have been signed in here.
          client.clear();
          // Known before the page opens, so that focus lands on the page and not on a wait.
          await client.query(accountQuery).catch(() => undefined);
          await navigate('/account', { replace: true });
        })
      }
    >
      <PasswordField
        name="password"
        label={ta('account.password')}
        autoComplete="current-password"
      />
      {error !== undefined && <Problem error={error} />}
      <Button
        type="submit"
        isPending={form.formState.isSubmitting}
        pendingLabel={ta('account.confirm.sending')}
      >
        {ta('account.confirm.submit')}
      </Button>
      <p>
        <TextLink to="/reset-password">{ta('account.confirm.forgot')}</TextLink>
      </p>
    </Form>
  );
}
