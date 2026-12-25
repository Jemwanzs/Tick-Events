import { useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useNavigate } from 'react-router';
import type { FieldPath, UseFormReturn } from 'react-hook-form';
import * as v from 'valibot';

import { ApiError, apiAsk } from '../../shared/api/client';
import { CheckboxGroupField, TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { knownText, tc } from '../../shared/i18n/console';
import { Button } from '../../shared/ui/button';
import { TextLink } from '../../shared/ui/link';
import { showToast } from '../../shared/ui/toast';
import { useAttempt } from '../account/problem';
import { emailAddress } from '../account/rules';
import { useIdentityCheck } from '../account/security/identity-check';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed, staffRoleName } from './console-page';
import { consoleKey } from './queries';
import { ConsoleRefusal } from './refusal';
import { MANAGE_PERMISSION } from './staff-invitations';
import { useConsole } from './use-console';

/** The API's own limit for a reason. */
const LONGEST_REASON = 1000;

/** In the order the API lists them. */
const ROLES = [
  'platform_owner',
  'super_administrator',
  'operations_administrator',
  'security_administrator',
  'finance_administrator',
  'support_administrator',
  'compliance_administrator',
  'platform_auditor',
] as const;

/** Roles that can change staff, settings or security: offering one waits for approval (D-193). */
const NEEDS_APPROVAL: readonly string[] = [
  'platform_owner',
  'super_administrator',
  'security_administrator',
];

const schema = v.object({
  email: emailAddress(),
  roles: v.pipe(v.array(v.string()), v.minLength(1, tc('console.invite.problems.roles'))),
  reason: v.pipe(
    v.string(),
    v.trim(),
    v.minLength(1, tc('console.invite.problems.reason')),
    v.maxLength(LONGEST_REASON, tc('console.invite.problems.tooLong')),
  ),
});

type Fields = v.InferInput<typeof schema>;

/** Shows what the API refused next to its fields. False if the error is about more. */
function showProblems(form: UseFormReturn<Fields, unknown, Fields>, error: unknown): boolean {
  if (!(error instanceof ApiError) || error.fields.length === 0) return false;
  const names = ['email', 'roles', 'reason'];
  if (!error.fields.every(({ field }) => names.includes(field))) return false;
  for (const { field, code } of error.fields) {
    const message =
      knownText(`console.invite.problems.${code}`) ?? tc('console.invite.problems.NOT_VALID');
    form.setError(field as FieldPath<Fields>, { type: 'server', message });
  }
  return true;
}

/** Invites someone to the staff. A page, not a dialog, so that a stray press loses nothing. */
export function InvitePage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.invite.title')} lead={tc('console.invite.lead')}>
      <p>
        <TextLink to={`${consoleBase}/staff`}>{tc('console.staff.back')}</TextLink>
      </p>
      {may(MANAGE_PERMISSION) ? <InviteForm /> : <NotAllowed />}
    </ConsolePage>
  );
}

function InviteForm(): ReactNode {
  const { person, access } = useConsole();
  const client = useQueryClient();
  const navigate = useNavigate();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(schema, { email: '', roles: [], reason: '' });
  // Only a platform owner offers the owner role (D-193).
  const offered = ROLES.filter(
    (role) => role !== 'platform_owner' || access.roles.includes('platform_owner'),
  );
  const option = (role: string) => ({ value: role, label: staffRoleName(role) });
  return (
    <div className="measure">
      <Form
        form={form}
        onValid={(invitation) =>
          attempt(async () => {
            let answer;
            try {
              answer = await confirmed(() =>
                apiAsk(
                  'post',
                  '/api/v1/staff/invitations',
                  (body) => typeof body.invitationId === 'string',
                  invitation,
                ),
              );
            } catch (reason) {
              if (showProblems(form, reason)) return;
              throw reason;
            }
            void client.invalidateQueries({ queryKey: consoleKey(person) });
            const { email } = invitation;
            if (answer.outcome === 'requested' && answer.requestId) {
              showToast(tc('console.invite.requested', { email }), 'success');
              await navigate(`${consoleBase}/approvals/${answer.requestId}`);
            } else {
              showToast(tc('console.invite.sent', { email }), 'success');
              await navigate(`${consoleBase}/staff`);
            }
          })
        }
      >
        <TextField
          name="email"
          label={tc('console.staff.email')}
          description={tc('console.invite.emailHint')}
          type="email"
          autoComplete="off"
        />
        <CheckboxGroupField
          name="roles"
          label={tc('console.staff.roles')}
          groups={[
            {
              label: tc('console.invite.atOnce'),
              options: offered.filter((role) => !NEEDS_APPROVAL.includes(role)).map(option),
            },
            {
              label: tc('console.invite.withApproval'),
              options: offered.filter((role) => NEEDS_APPROVAL.includes(role)).map(option),
            },
          ]}
        />
        <TextField
          name="reason"
          label={tc('console.invite.reason')}
          description={tc('console.invite.reasonHint')}
          autoComplete="off"
        />
        {error !== undefined && <ConsoleRefusal error={error} />}
        <div>
          <Button
            type="submit"
            isPending={form.formState.isSubmitting}
            pendingLabel={tc('console.invite.sending')}
          >
            {tc('console.invite.submit')}
          </Button>
        </div>
      </Form>
      {dialog}
    </div>
  );
}
