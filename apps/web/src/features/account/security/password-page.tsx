import { useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useNavigate } from 'react-router';
import * as v from 'valibot';

import { apiSend } from '../../../shared/api/client';
import { Form, useSchemaForm } from '../../../shared/forms/form';
import { ta } from '../../../shared/i18n/account';
import { Button } from '../../../shared/ui/button';
import { showToast } from '../../../shared/ui/toast';
import { useAccount } from '../account-area';
import { NewPasswordFields } from '../new-password-fields';
import { Problem, showFieldProblems, useAttempt } from '../problem';
import { newPassword, repeated } from '../rules';
import { noProof, ProofFields, useProof } from './proof';
import { securityKey } from './queries';
import { Subpage } from './subpage';

export function PasswordPage(): ReactNode {
  const { id, email } = useAccount();
  const client = useQueryClient();
  const navigate = useNavigate();
  const { asksCode, rules, showRefusal } = useProof();
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(
    (values: { password: string }) =>
      v.object({ ...rules, password: newPassword(), repeat: repeated(values.password) }),
    { ...noProof, password: '', repeat: '' },
  );
  return (
    <Subpage title={ta('account.password.title')} lead={ta('account.password.lead')}>
      <Form
        form={form}
        onValid={({ currentPassword, code, password }) =>
          attempt(async () => {
            try {
              await apiSend('put', '/api/v1/account/password', {
                currentPassword,
                newPassword: password,
                ...(asksCode ? { code } : {}),
              });
            } catch (reason) {
              if (showFieldProblems(form, reason)) return;
              if (await showRefusal(form.setError, reason)) return;
              throw reason;
            }
            // The other sessions are gone.
            void client.invalidateQueries({ queryKey: securityKey(id) });
            showToast(ta('account.password.done'), 'success');
            await navigate('/account/security');
          })
        }
      >
        {/* For password managers, which then save it with the right account. */}
        <input type="text" autoComplete="username" value={email} readOnly hidden />
        <ProofFields asksCode={asksCode} />
        <NewPasswordFields label={ta('account.reset.new')} />
        {error !== undefined && <Problem error={error} />}
        <Button
          type="submit"
          isPending={form.formState.isSubmitting}
          pendingLabel={ta('account.reset.sending')}
        >
          {ta('account.password.title')}
        </Button>
      </Form>
    </Subpage>
  );
}
