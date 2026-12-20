import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { Navigate, useLocation } from 'react-router';
import * as v from 'valibot';

import { ApiError, apiSend } from '../../shared/api/client';
import { CheckboxField, PasswordField, TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { ta } from '../../shared/i18n/account';
import { Button } from '../../shared/ui/button';
import { TextLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { accountQuery } from './account';
import { EntryPage } from './entry-page';
import { Problem, useAttempt } from './problem';
import { emailAddress, existingPassword } from './rules';

interface Credentials {
  email: string;
  password: string;
  staySignedIn: boolean;
}

/** The page of this app that asked for a sign-in, if one did. */
function wanted(state: unknown): string {
  const from =
    typeof state === 'object' && state !== null && 'from' in state ? state.from : undefined;
  return typeof from === 'string' && /^\/(?![/\\])/.test(from) ? from : '/account';
}

export function SignInPage(): ReactNode {
  const location = useLocation();
  const client = useQueryClient();
  const account = useQuery(accountQuery);
  const { error, attempt } = useAttempt();
  /** Right, but not enough: the account asks for a code too. Kept in memory only. */
  const [proven, setProven] = useState<Credentials>();

  if (account.isSuccess) return <Navigate to={wanted(location.state)} replace />;

  const signIn = (credentials: Credentials, code?: string) =>
    attempt(async () => {
      try {
        await apiSend('post', '/api/v1/sessions', {
          ...credentials,
          ...(code === undefined ? {} : { code }),
        });
      } catch (reason) {
        const refusal = reason instanceof ApiError ? reason.code : undefined;
        if (refusal === 'SECOND_STEP_NEEDED') {
          setProven(credentials);
          return;
        }
        // The password was changed elsewhere between the two steps.
        if (refusal === 'WRONG_CREDENTIALS') setProven(undefined);
        throw reason;
      }
      // Brings the account, and with it the redirect above.
      await client.query({ ...accountQuery, staleTime: 0 });
    });

  const problem = error !== undefined && <SignInProblem error={error} />;
  if (proven) {
    return (
      <EntryPage title={ta('account.code.title')} lead={ta('account.code.lead')} startAtField>
        <CodeForm
          problem={problem}
          onCode={(code) => signIn(proven, code)}
          onBack={() => {
            setProven(undefined);
          }}
        />
      </EntryPage>
    );
  }
  return (
    <EntryPage title={ta('account.signIn.title')} lead={ta('account.signIn.lead')}>
      <PasswordForm problem={problem} onCredentials={signIn} />
      <p>
        {ta('account.signIn.newHere')}{' '}
        <TextLink to="/create-account">{ta('account.createInstead')}</TextLink>
      </p>
    </EntryPage>
  );
}

function SignInProblem({ error }: { error: unknown }): ReactNode {
  const code = error instanceof ApiError ? error.code : undefined;
  if (code === 'WRONG_CODE') {
    return <InlineAlert tone="error" title={ta('account.problems.wrongCode')} announce />;
  }
  // The API does not say which of these it is, because a stranger may be asking.
  if (code === 'WRONG_CREDENTIALS') {
    return (
      <InlineAlert
        tone="error"
        title={ta('account.problems.credentials')}
        announce
        action={<TextLink to="/confirm-email">{ta('account.signIn.resend')}</TextLink>}
      >
        {ta('account.problems.credentialsHint')}
      </InlineAlert>
    );
  }
  return <Problem error={error} />;
}

function PasswordForm({
  problem,
  onCredentials,
}: {
  problem: ReactNode;
  onCredentials: (credentials: Credentials) => Promise<void>;
}): ReactNode {
  const form = useSchemaForm(
    v.object({
      email: emailAddress(),
      password: existingPassword(),
      staySignedIn: v.boolean(),
    }),
    { email: '', password: '', staySignedIn: false },
  );
  return (
    <Form form={form} onValid={onCredentials}>
      <TextField name="email" label={ta('account.email')} type="email" autoComplete="username" />
      <div className="grid gap-3">
        <PasswordField
          name="password"
          label={ta('account.password')}
          autoComplete="current-password"
        />
        <p>
          <TextLink to="/reset-password">{ta('account.signIn.forgot')}</TextLink>
        </p>
      </div>
      <CheckboxField
        name="staySignedIn"
        label={ta('account.signIn.stay')}
        description={ta('account.signIn.stayHint')}
      />
      {problem}
      <Button
        type="submit"
        isPending={form.formState.isSubmitting}
        pendingLabel={ta('account.signIn.sending')}
      >
        {ta('account.signIn.submit')}
      </Button>
    </Form>
  );
}

function CodeForm({
  problem,
  onCode,
  onBack,
}: {
  problem: ReactNode;
  onCode: (code: string) => Promise<void>;
  onBack: () => void;
}): ReactNode {
  const form = useSchemaForm(
    v.object({ code: v.pipe(v.string(), v.trim(), v.nonEmpty(ta('account.problems.code'))) }),
    { code: '' },
  );
  return (
    <Form form={form} onValid={({ code }) => onCode(code)}>
      {/* Recovery codes have letters, so the keyboard is not limited to digits. */}
      <TextField
        name="code"
        label={ta('account.code.label')}
        description={ta('account.code.hint')}
        autoComplete="one-time-code"
      />
      {problem}
      <Button
        type="submit"
        isPending={form.formState.isSubmitting}
        pendingLabel={ta('account.signIn.sending')}
      >
        {ta('account.signIn.submit')}
      </Button>
      <Button variant="quiet" onClick={onBack}>
        {ta('account.code.back')}
      </Button>
    </Form>
  );
}
