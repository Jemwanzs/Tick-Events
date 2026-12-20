import { useState, type ReactNode } from 'react';
import * as v from 'valibot';

import { apiSend } from '../../shared/api/client';
import { TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { optionalText, requiredText } from '../../shared/forms/schemas';
import { ta } from '../../shared/i18n/account';
import { Button } from '../../shared/ui/button';
import { TextLink } from '../../shared/ui/link';
import { EmailSent } from './email-sent';
import { EntryPage } from './entry-page';
import { NewPasswordFields } from './new-password-fields';
import { Problem, showFieldProblems, useAttempt } from './problem';
import { emailAddress, newPassword, repeated } from './rules';

const schema = (values: { password: string }) =>
  v.object({
    firstName: requiredText(ta('account.problems.firstName')),
    lastName: optionalText(),
    email: emailAddress(),
    password: newPassword(),
    repeat: repeated(values.password),
  });

/**
 * Creating an account. The API answers the same for an address that has one already,
 * so this page cannot tell either: the message that arrives explains it.
 */
export function RegisterPage(): ReactNode {
  const [sentTo, setSentTo] = useState<string>();
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(schema, {
    firstName: '',
    lastName: '',
    email: '',
    password: '',
    repeat: '',
  });

  if (sentTo !== undefined) {
    return (
      <EntryPage
        title={ta('account.sent.title')}
        lead={ta('account.sent.register', { email: sentTo })}
      >
        <EmailSent
          onAgain={() => apiSend('post', '/api/v1/email-verifications', { email: sentTo })}
          onOtherAddress={() => {
            setSentTo(undefined);
          }}
        />
      </EntryPage>
    );
  }
  return (
    <EntryPage title={ta('account.register.title')} lead={ta('account.register.lead')}>
      <Form
        form={form}
        onValid={({ firstName, lastName, email, password }) =>
          attempt(async () => {
            const person = { firstName, lastName: lastName || null, email, password };
            try {
              await apiSend('post', '/api/v1/registrations', person);
            } catch (reason) {
              if (showFieldProblems(form, reason)) return;
              throw reason;
            }
            // Going back to the form keeps the names, not the password.
            form.resetField('password');
            form.resetField('repeat');
            setSentTo(email);
          })
        }
      >
        <TextField name="firstName" label={ta('account.firstName')} autoComplete="given-name" />
        <TextField
          name="lastName"
          label={ta('account.lastName')}
          autoComplete="family-name"
          isOptional
        />
        <TextField name="email" label={ta('account.email')} type="email" autoComplete="username" />
        <NewPasswordFields label={ta('account.password')} />
        {error !== undefined && <Problem error={error} />}
        <Button
          type="submit"
          isPending={form.formState.isSubmitting}
          pendingLabel={ta('account.register.sending')}
        >
          {ta('account.register.submit')}
        </Button>
      </Form>
      <p>
        {ta('account.register.haveOne')}{' '}
        <TextLink to="/sign-in">{ta('account.signInInstead')}</TextLink>
      </p>
    </EntryPage>
  );
}
