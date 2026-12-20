import { useState, type ReactNode } from 'react';
import * as v from 'valibot';

import { ApiError, apiSend } from '../../../shared/api/client';
import { Form, useSchemaForm } from '../../../shared/forms/form';
import { ta } from '../../../shared/i18n/account';
import { Button } from '../../../shared/ui/button';
import { Dialog } from '../../../shared/ui/dialog';
import { Cancelled, Problem, useAttempt } from '../problem';
import { noProof, ProofFields, useProof } from './proof';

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
  const { asksCode, rules, showRefusal } = useProof();
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(v.object(rules), noProof);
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
        {error !== undefined && <Problem error={error} />}
        <Button
          type="submit"
          isPending={form.formState.isSubmitting}
          pendingLabel={ta('account.identity.sending')}
        >
          {ta('account.identity.submit')}
        </Button>
      </Form>
    </>
  );
}
