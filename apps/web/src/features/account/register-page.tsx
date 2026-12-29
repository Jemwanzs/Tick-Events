import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useEffect, useState, type ReactNode } from 'react';
import * as v from 'valibot';

import { apiSend } from '../../shared/api/client';
import { CheckboxField, TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { optionalText, requiredText } from '../../shared/forms/schemas';
import { ta } from '../../shared/i18n/account';
import { Button } from '../../shared/ui/button';
import { TextLink } from '../../shared/ui/link';
import { askedOfNewAccount, isMissing, isOutOfDate, legalInForceQuery } from '../legal/legal';
import { TermsLinks } from '../legal/terms';
import { EmailSent } from './email-sent';
import { EntryPage } from './entry-page';
import { NewPasswordFields } from './new-password-fields';
import { Problem, showFieldProblems, useAttempt } from './problem';
import { emailAddress, newPassword, repeated } from './rules';

const schema = (values: { password: string; termsAsked: boolean }) =>
  v.object({
    firstName: requiredText(ta('account.problems.firstName')),
    lastName: optionalText(),
    email: emailAddress(),
    password: newPassword(),
    repeat: repeated(values.password),
    // Whether published documents ask a new account to accept them now.
    termsAsked: v.boolean(),
    accepted: values.termsAsked ? v.literal(true, ta('account.legal.acceptRequired')) : v.boolean(),
  });

/**
 * Creating an account. The API answers the same for an address that has one already,
 * so this page cannot tell either: the message that arrives explains it.
 *
 * When published documents ask a new account to accept them, the form links to each
 * and asks for acceptance; when none do, it shows no box that would link to nothing
 * (GAP-040). The API decides which versions are asked and refuses anything else.
 */
export function RegisterPage(): ReactNode {
  const [sentTo, setSentTo] = useState<string>();
  const { error, attempt } = useAttempt();
  const client = useQueryClient();
  const legal = useQuery(legalInForceQuery);
  const asked = askedOfNewAccount(legal.data?.items ?? []);
  const form = useSchemaForm(schema, {
    firstName: '',
    lastName: '',
    email: '',
    password: '',
    repeat: '',
    termsAsked: false,
    accepted: false,
  });
  const termsAsked = asked.length > 0;
  useEffect(() => {
    form.setValue('termsAsked', termsAsked);
  }, [form, termsAsked]);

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
            const person = {
              firstName,
              lastName: lastName || null,
              email,
              password,
              acceptedVersions: asked.map((version) => version.versionId),
            };
            try {
              await apiSend('post', '/api/v1/registrations', person);
            } catch (reason) {
              // A version changed while the form was open: show the new one to accept.
              if (
                isOutOfDate(reason, 'acceptedVersions') ||
                isMissing(reason, 'acceptedVersions')
              ) {
                form.setValue('accepted', false);
                form.setError('accepted', { message: ta('account.legal.outOfDate') });
                await client.invalidateQueries({ queryKey: legalInForceQuery.queryKey });
                return;
              }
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
        {asked.length > 0 && (
          <div className="stack">
            <p>{ta('account.legal.acceptIntro')}</p>
            <TermsLinks versions={asked} exact />
            <CheckboxField name="accepted" label={ta('account.legal.acceptLabel')} />
          </div>
        )}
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
