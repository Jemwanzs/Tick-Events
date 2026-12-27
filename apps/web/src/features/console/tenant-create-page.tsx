import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useNavigate, useParams } from 'react-router';
import type { FieldPath, UseFormReturn } from 'react-hook-form';
import * as v from 'valibot';

import { ApiError, apiAsk, apiSend } from '../../shared/api/client';
import { TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { knownText, tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { Button } from '../../shared/ui/button';
import { TextLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { showToast } from '../../shared/ui/toast';
import { useAttempt } from '../account/problem';
import { emailAddress } from '../account/rules';
import { useIdentityCheck } from '../account/security/identity-check';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { consoleKey, tenantQuery, type TenantProfile } from './queries';
import { ConsoleRefusal, ConsoleUnread } from './refusal';
import { CREATE_PERMISSION, TENANTS_PERMISSION } from './tenants-page';
import { useConsole } from './use-console';

/** The API's own limits. */
const LONGEST_NAME = 200;
const LONGEST_REASON = 1000;

const reason = v.pipe(
  v.string(),
  v.trim(),
  v.minLength(1, tc('console.change.problems.reason')),
  v.maxLength(LONGEST_REASON, tc('console.change.problems.TOO_LONG')),
);
const createSchema = v.object({
  name: v.pipe(
    v.string(),
    v.trim(),
    v.minLength(1, tc('console.tenantCreate.problems.name')),
    v.maxLength(LONGEST_NAME, tc('console.tenantCreate.problems.nameTooLong')),
  ),
  email: emailAddress(),
  reason,
});
const inviteSchema = v.object({ email: emailAddress(), reason });

/** Whether staff may invite an owner for this workspace now, as the API would allow. */
export function mayInviteOwner(
  profile: TenantProfile,
  may: (permission: string) => boolean,
): boolean {
  return (
    profile.tenant.state === 'draft' &&
    profile.ownerInvitation !== undefined &&
    may(CREATE_PERMISSION)
  );
}

/** Puts what the API refused next to the fields. False if the error is about more. */
function showProblems<Fields extends Record<string, string>>(
  form: UseFormReturn<Fields, unknown, Fields>,
  error: unknown,
  names: readonly string[],
): boolean {
  if (!(error instanceof ApiError) || error.fields.length === 0) return false;
  if (!error.fields.every(({ field }) => names.includes(field))) return false;
  for (const { field, code } of error.fields) {
    const message =
      knownText(`console.tenantCreate.problems.${code}`) ??
      knownText(`console.change.problems.${code}`) ??
      tc('console.change.problems.NOT_VALID');
    form.setError(field as FieldPath<Fields>, { type: 'server', message });
  }
  return true;
}

/**
 * Sets up a workspace for an organizer (D-291). It starts as a draft with nobody in
 * it; the invited person becomes its owner by accepting with their own account.
 */
export function CreateTenantPage(): ReactNode {
  const { may } = useConsole();
  const allowed = may(TENANTS_PERMISSION) && may(CREATE_PERMISSION);
  return (
    <ConsolePage title={tc('console.tenantCreate.title')} lead={tc('console.tenantCreate.lead')}>
      <p>
        <TextLink to={`${consoleBase}/tenants`}>{tc('console.tenants.back')}</TextLink>
      </p>
      {allowed ? <CreateForm /> : <NotAllowed />}
    </ConsolePage>
  );
}

function CreateForm(): ReactNode {
  const { person } = useConsole();
  const client = useQueryClient();
  const navigate = useNavigate();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  // One key for this form: sending it again returns the same workspace, not a second.
  const [key] = useState(() => crypto.randomUUID());
  const form = useSchemaForm(createSchema, { name: '', email: '', reason: '' });
  return (
    <div className="measure">
      <Form
        form={form}
        onValid={(values) =>
          attempt(async () => {
            let made;
            try {
              made = await confirmed(() =>
                apiAsk('post', '/api/v1/staff/tenants', (body) => typeof body.id === 'string', {
                  ...values,
                  key,
                }),
              );
            } catch (refused) {
              if (showProblems(form, refused, ['name', 'email', 'reason'])) return;
              throw refused;
            }
            void client.invalidateQueries({ queryKey: consoleKey(person) });
            showToast(tc('console.tenantCreate.done', { name: values.name }), 'success');
            await navigate(`${consoleBase}/tenants/${made.id}`);
          })
        }
      >
        <TextField
          name="name"
          label={tc('console.tenantCreate.name')}
          description={tc('console.tenantCreate.nameHint')}
          autoComplete="off"
        />
        <TextField
          name="email"
          type="email"
          label={tc('console.tenantCreate.email')}
          description={tc('console.tenantCreate.emailHint')}
          autoComplete="off"
        />
        <TextField
          name="reason"
          label={tc('console.change.reason')}
          description={tc('console.tenantCreate.reasonHint')}
          autoComplete="off"
        />
        {error !== undefined && <ConsoleRefusal error={error} />}
        <div>
          <Button
            type="submit"
            isPending={form.formState.isSubmitting}
            pendingLabel={tc('console.change.saving')}
          >
            {tc('console.tenantCreate.submit')}
          </Button>
        </div>
      </Form>
      {dialog}
    </div>
  );
}

/**
 * Invites the owner of a workspace staff set up again, to the same or a corrected
 * address, while nobody has accepted. The invitation before stops working.
 */
export function InviteOwnerPage(): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(TENANTS_PERMISSION) && may(CREATE_PERMISSION);
  const { data, error, refetch } = useQuery({ ...tenantQuery(person, id), enabled: allowed });
  const title = tc('console.tenantCreate.invite.title');
  if (!allowed) {
    return (
      <ConsolePage title={title}>
        <NotAllowed />
      </ConsolePage>
    );
  }
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    return (
      <ConsolePage title={title}>
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      </ConsolePage>
    );
  }
  const { tenant } = data;
  return (
    <ConsolePage title={title} lead={tc('console.tenantCreate.invite.lead', { name: tenant.name })}>
      <p>
        <TextLink to={`${consoleBase}/tenants/${tenant.id}`}>
          {tc('console.change.back', { name: tenant.name })}
        </TextLink>
      </p>
      {mayInviteOwner(data, may) ? (
        <InviteForm tenant={tenant} />
      ) : (
        <InlineAlert tone="info" title={tc('console.tenantCreate.invite.unavailable')}>
          {tc('console.tenantCreate.invite.unavailableHint')}
        </InlineAlert>
      )}
    </ConsolePage>
  );
}

function InviteForm({ tenant }: { tenant: TenantProfile['tenant'] }): ReactNode {
  const { person } = useConsole();
  const client = useQueryClient();
  const navigate = useNavigate();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(inviteSchema, { email: '', reason: '' });
  return (
    <div className="measure">
      <Form
        form={form}
        onValid={(values) =>
          attempt(async () => {
            try {
              await confirmed(() =>
                apiSend('post', ['/api/v1/staff/tenants/{id}/owner-invitation', tenant.id], values),
              );
            } catch (refused) {
              if (showProblems(form, refused, ['email', 'reason'])) return;
              throw refused;
            }
            void client.invalidateQueries({ queryKey: consoleKey(person) });
            showToast(tc('console.tenantCreate.invite.done'), 'success');
            await navigate(`${consoleBase}/tenants/${tenant.id}`);
          })
        }
      >
        <TextField
          name="email"
          type="email"
          label={tc('console.tenantCreate.email')}
          description={tc('console.tenantCreate.invite.emailHint')}
          autoComplete="off"
        />
        <TextField
          name="reason"
          label={tc('console.change.reason')}
          description={tc('console.tenantCreate.reasonHint')}
          autoComplete="off"
        />
        {error !== undefined && <ConsoleRefusal error={error} />}
        <div>
          <Button
            type="submit"
            isPending={form.formState.isSubmitting}
            pendingLabel={tc('console.change.saving')}
          >
            {tc('console.tenantCreate.invite.submit')}
          </Button>
        </div>
      </Form>
      {dialog}
    </div>
  );
}
