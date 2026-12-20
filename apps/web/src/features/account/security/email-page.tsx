import { useState, type ReactNode } from 'react';
import * as v from 'valibot';

import { apiSend } from '../../../shared/api/client';
import { TextField } from '../../../shared/forms/fields';
import { Form, useSchemaForm } from '../../../shared/forms/form';
import { ta } from '../../../shared/i18n/account';
import { Button } from '../../../shared/ui/button';
import { useAccount } from '../account-area';
import { Problem, showFieldProblems, useAttempt } from '../problem';
import { emailAddress } from '../rules';
import { useIdentityCheck } from './identity-check';
import { Subpage } from './subpage';

/** Asks for another email address. It is used once its link has been opened. */
export function EmailPage(): ReactNode {
  const { email: current } = useAccount();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const [sentTo, setSentTo] = useState<string>();
  const form = useSchemaForm(v.object({ email: emailAddress() }), { email: '' });

  if (sentTo !== undefined) {
    return (
      <Subpage
        title={ta('account.sent.title')}
        lead={ta('account.newEmail.sent', { email: sentTo })}
      >
        <p>{ta('account.newEmail.sentHint', { email: current })}</p>
        <p className="muted">{ta('account.sent.hint')}</p>
        <Button
          variant="secondary"
          onClick={() => {
            setSentTo(undefined);
          }}
        >
          {ta('account.sent.otherAddress')}
        </Button>
      </Subpage>
    );
  }
  return (
    <Subpage
      title={ta('account.newEmail.title')}
      lead={ta('account.newEmail.lead', { email: current })}
    >
      <Form
        form={form}
        onValid={({ email }) =>
          attempt(async () => {
            try {
              await confirmed(() => apiSend('post', '/api/v1/account/email', { email }));
            } catch (reason) {
              if (showFieldProblems(form, reason)) return;
              throw reason;
            }
            setSentTo(email);
          })
        }
      >
        <TextField
          name="email"
          label={ta('account.newEmail.label')}
          type="email"
          autoComplete="email"
        />
        {error !== undefined && <Problem error={error} />}
        <Button
          type="submit"
          isPending={form.formState.isSubmitting}
          pendingLabel={ta('account.sent.sending')}
        >
          {ta('account.link.send')}
        </Button>
      </Form>
      {dialog}
    </Subpage>
  );
}
