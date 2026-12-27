import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import * as v from 'valibot';

import { ApiError, apiAsk, apiSend } from '../../../shared/api/client';
import { Form, useSchemaForm } from '../../../shared/forms/form';
import { ta } from '../../../shared/i18n/account';
import { Button } from '../../../shared/ui/button';
import { Dialog } from '../../../shared/ui/dialog';
import { canUsePasskeys, signWithPasskey } from '../passkey';
import { passkeyAlert } from '../passkey-problem';
import { Cancelled, Problem, useAttempt } from '../problem';
import { useAccount } from '../use-account';
import { noProof, ProofFields, useProof } from './proof';
import { passkeysQuery } from './queries';

interface Paused {
  goOn: () => void;
  stop: () => void;
}

/**
 * For changes that the API makes only just after someone has shown who they are. Give
 * such a request to `confirmed`: if the API refuses it for that reason, the dialog asks
 * for the password and the request is made again. Closing the dialog rejects with
 * `Cancelled`. Put `dialog` outside any form.
 */
export function useIdentityCheck(): {
  confirmed: <T>(request: () => Promise<T>) => Promise<T>;
  dialog: ReactNode;
} {
  const [paused, setPaused] = useState<Paused>();
  return {
    confirmed: async (request) => {
      try {
        return await request();
      } catch (reason) {
        if (!(reason instanceof ApiError && reason.code === 'NOT_CONFIRMED')) throw reason;
      }
      await new Promise<void>((resolve, reject) => {
        setPaused({
          goOn: resolve,
          stop: () => {
            reject(new Cancelled());
          },
        });
      });
      return await request();
    },
    dialog: (
      <Dialog
        title={ta('account.identity.title')}
        isOpen={paused !== undefined}
        onOpenChange={() => {
          paused?.stop();
          setPaused(undefined);
        }}
      >
        <IdentityForm
          onConfirmed={() => {
            paused?.goOn();
            setPaused(undefined);
          }}
        />
      </Dialog>
    ),
  };
}

function IdentityForm({ onConfirmed }: { onConfirmed: () => void }): ReactNode {
  const { id } = useAccount();
  const { asksCode, rules, showRefusal } = useProof();
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(v.object(rules), noProof);
  const { data: passkeys } = useQuery({ ...passkeysQuery(id), enabled: canUsePasskeys() });
  const [usingPasskey, setUsingPasskey] = useState(false);
  const confirmWithPasskey = () =>
    attempt(async () => {
      const { ceremony, options } = await apiAsk(
        'post',
        '/api/v1/sessions/current/passkey',
        (body) => typeof body.ceremony === 'string' && typeof body.options === 'object',
      );
      const credential = await signWithPasskey(options);
      await apiSend('post', '/api/v1/sessions/current/passkey/confirm', { ceremony, credential });
      onConfirmed();
    });
  return (
    <>
      <p>{ta('account.identity.lead')}</p>
      <Form
        form={form}
        onValid={({ currentPassword, code }) =>
          attempt(async () => {
            try {
              await apiSend('post', '/api/v1/sessions/current/confirm', {
                password: currentPassword,
                ...(asksCode ? { code } : {}),
              });
            } catch (reason) {
              if (await showRefusal(form.setError, reason)) return;
              throw reason;
            }
            onConfirmed();
          })
        }
      >
        <ProofFields asksCode={asksCode} />
        {error !== undefined && (passkeyAlert(error) ?? <Problem error={error} />)}
        <Button
          type="submit"
          isPending={form.formState.isSubmitting}
          pendingLabel={ta('account.identity.sending')}
        >
          {ta('account.identity.submit')}
        </Button>
        {/* With a passkey, the device's PIN, fingerprint or face takes the place of both. */}
        {passkeys && passkeys.items.length > 0 && (
          <Button
            variant="secondary"
            isPending={usingPasskey}
            pendingLabel={ta('account.identity.sending')}
            onClick={() => {
              setUsingPasskey(true);
              void confirmWithPasskey().finally(() => {
                setUsingPasskey(false);
              });
            }}
          >
            {ta('account.passkey.confirm')}
          </Button>
        )}
      </Form>
    </>
  );
}
