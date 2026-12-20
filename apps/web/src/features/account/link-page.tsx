import { useState, type ReactNode } from 'react';
import * as v from 'valibot';

import { ApiError, apiSend } from '../../shared/api/client';
import { TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { ta } from '../../shared/i18n/account';
import { Button } from '../../shared/ui/button';
import { TextLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { EmailSent } from './email-sent';
import { EntryPage } from './entry-page';
import { Problem, showFieldProblems, useAttempt } from './problem';
import { emailAddress } from './rules';
import { useLinkToken } from './use-link-token';

const requests = {
  confirm: '/api/v1/email-verifications',
  reset: '/api/v1/password-resets',
} as const;

/** Whether the API refused the link itself, rather than what was entered with it. */
export function isDeadLink(error: unknown): boolean {
  return (
    error instanceof ApiError &&
    // An old link, to an account that has two-step sign-in by now, opens nothing.
    (error.code === 'LINK_NOT_VALID' || error.code === 'SECOND_STEP_NEEDED')
  );
}

/**
 * A page that a link in an email leads to. Without a link that works, it offers to
 * send one: this is also where "Forgot your password?" goes.
 */
export function LinkPage({
  kind,
  done,
  children,
}: {
  kind: keyof typeof requests;
  /** What to show once the link has done its work, if the person stays here. */
  done?: { title: string; lead: string; content: ReactNode } | undefined;
  /** The form that uses the link. */
  children: (token: string, onDead: () => void) => ReactNode;
}): ReactNode {
  const token = useLinkToken();
  const [dead, setDead] = useState<string>();
  const [sentTo, setSentTo] = useState<string>();
  const request = (email: string) => apiSend('post', requests[kind], { email });

  if (done) {
    return (
      <EntryPage title={done.title} lead={done.lead}>
        {done.content}
      </EntryPage>
    );
  }
  if (token !== '' && token !== dead) {
    return (
      <EntryPage title={ta(`account.${kind}.title`)} lead={ta(`account.${kind}.lead`)}>
        {children(token, () => {
          setDead(token);
        })}
      </EntryPage>
    );
  }
  if (sentTo !== undefined) {
    return (
      <EntryPage
        title={ta('account.sent.title')}
        lead={ta(`account.sent.${kind}`, { email: sentTo })}
      >
        <EmailSent
          onAgain={() => request(sentTo)}
          onOtherAddress={() => {
            setSentTo(undefined);
          }}
        />
      </EntryPage>
    );
  }
  return (
    <EntryPage title={ta(`account.${kind}.requestTitle`)} lead={ta(`account.${kind}.requestLead`)}>
      {dead !== undefined && (
        <InlineAlert tone="warning" title={ta('account.link.deadTitle')} announce>
          {ta('account.link.dead')}
        </InlineAlert>
      )}
      <RequestForm
        onRequest={async (email) => {
          await request(email);
          setSentTo(email);
        }}
      />
      <p>
        <TextLink to="/sign-in">{ta('account.link.back')}</TextLink>
      </p>
    </EntryPage>
  );
}

function RequestForm({ onRequest }: { onRequest: (email: string) => Promise<void> }): ReactNode {
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(v.object({ email: emailAddress() }), { email: '' });
  return (
    <Form
      form={form}
      onValid={({ email }) =>
        attempt(async () => {
          try {
            await onRequest(email);
          } catch (reason) {
            if (!showFieldProblems(form, reason)) throw reason;
          }
        })
      }
    >
      <TextField name="email" label={ta('account.email')} type="email" autoComplete="username" />
      {error !== undefined && <Problem error={error} />}
      <Button
        type="submit"
        isPending={form.formState.isSubmitting}
        pendingLabel={ta('account.sent.sending')}
      >
        {ta('account.link.send')}
      </Button>
    </Form>
  );
}
