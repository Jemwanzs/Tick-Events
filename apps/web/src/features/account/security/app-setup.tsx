import type { ReactNode } from 'react';
import * as v from 'valibot';

import { ApiError } from '../../../shared/api/client';
import { TextField } from '../../../shared/forms/fields';
import { Form, useSchemaForm } from '../../../shared/forms/form';
import { ta } from '../../../shared/i18n/account';
import { Button } from '../../../shared/ui/button';
import { Problem, useAttempt } from '../problem';
import { anyCode } from '../rules';
import { appAddress } from './app-address';
import { CopyButton } from './copy-button';
import { QrCode } from './qr-code';

/** Adding an authenticator app, and a first code from it to show that it works. */
export function AppSetup({
  email,
  secret,
  onCode,
  onBack,
}: {
  email: string;
  secret: string;
  onCode: (code: string) => Promise<void>;
  onBack: () => void;
}): ReactNode {
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(v.object({ code: anyCode() }), { code: '' });
  const key = secret.toUpperCase();
  return (
    <>
      <QrCode value={appAddress(email, key)} label={ta('account.app.qr')} />
      <p>{ta('account.app.byHand')}</p>
      <div className="cluster">
        <code className="secret-key">{key.match(/.{1,4}/g)?.join(' ')}</code>
        <CopyButton text={key}>{ta('account.app.copy')}</CopyButton>
      </div>
      <Form
        form={form}
        onValid={({ code }) =>
          attempt(async () => {
            try {
              await onCode(code);
            } catch (reason) {
              if (!(reason instanceof ApiError && reason.code === 'WRONG_CODE')) throw reason;
              form.setError('code', { type: 'server', message: ta('account.app.wrongCode') });
            }
          })
        }
      >
        <TextField
          name="code"
          label={ta('account.code.label')}
          description={ta('account.app.codeHint')}
          autoComplete="one-time-code"
          inputMode="numeric"
        />
        {error !== undefined && <Problem error={error} />}
        <div className="cluster">
          <Button
            type="submit"
            isPending={form.formState.isSubmitting}
            pendingLabel={ta('account.identity.sending')}
          >
            {ta('account.app.submit')}
          </Button>
          <Button variant="quiet" onClick={onBack}>
            {ta('account.app.cancel')}
          </Button>
        </div>
      </Form>
    </>
  );
}
