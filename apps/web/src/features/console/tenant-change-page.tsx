import { useQuery, useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useNavigate, useParams } from 'react-router';
import type { FieldPath, UseFormReturn } from 'react-hook-form';
import * as v from 'valibot';

import { ApiError, apiAsk, apiSend } from '../../shared/api/client';
import { RadioGroupField, TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { knownText, tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { Button } from '../../shared/ui/button';
import { TextLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { showToast } from '../../shared/ui/toast';
import { useAttempt } from '../account/problem';
import { useIdentityCheck } from '../account/security/identity-check';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { consoleKey, tenantQuery, type TenantProfile } from './queries';
import { ConsoleRefusal, ConsoleUnread } from './refusal';
import { TENANTS_PERMISSION } from './tenants-page';
import { useConsole } from './use-console';

export const SUSPEND_PERMISSION = 'platform.tenants.suspend';
export const RESTORE_PERMISSION = 'platform.tenants.restore';

/** The API's own limit for a reason. */
const LONGEST_REASON = 1000;

/** Why a workspace is suspended (D-199). */
export const SUSPENSION_KINDS = ['security', 'administrative'] as const;

type Step = 'suspend' | 'restore';

const reason = v.pipe(
  v.string(),
  v.trim(),
  v.minLength(1, tc('console.change.problems.reason')),
  v.maxLength(LONGEST_REASON, tc('console.change.problems.TOO_LONG')),
);
const suspendSchema = v.object({
  kind: v.picklist(SUSPENSION_KINDS, tc('console.tenantChange.problems.kind')),
  reason,
});
const restoreSchema = v.object({ reason });

/** What may be done to a workspace's state now, as the API would allow it. */
export function tenantSteps(
  tenant: TenantProfile['tenant'],
  may: (permission: string) => boolean,
): Step[] {
  if (['active', 'restricted'].includes(tenant.state) && may(SUSPEND_PERMISSION)) {
    return ['suspend'];
  }
  if (tenant.state === 'suspended' && may(RESTORE_PERMISSION)) return ['restore'];
  return [];
}

export function SuspendTenantPage(): ReactNode {
  return <TenantChange step="suspend" />;
}

export function RestoreTenantPage(): ReactNode {
  return <TenantChange step="restore" />;
}

/**
 * Suspending a workspace or lifting its suspension, on a page of its own with the
 * reason it needs, so that a stray press changes nothing. The API decides.
 */
function TenantChange({ step }: { step: Step }): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed =
    may(TENANTS_PERMISSION) && may(step === 'suspend' ? SUSPEND_PERMISSION : RESTORE_PERMISSION);
  const { data, error, refetch } = useQuery({ ...tenantQuery(person, id), enabled: allowed });
  const title = tc(`console.tenantChange.${step}.title`);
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
  const offered = tenantSteps(tenant, may).includes(step);
  return (
    <ConsolePage
      title={title}
      lead={tc(`console.tenantChange.${step}.lead`, { name: tenant.name })}
    >
      <p>
        <TextLink to={`${consoleBase}/tenants/${tenant.id}`}>
          {tc('console.change.back', { name: tenant.name })}
        </TextLink>
      </p>
      {offered ? (
        step === 'suspend' ? (
          <SuspendForm tenant={tenant} />
        ) : (
          <RestoreForm tenant={tenant} />
        )
      ) : (
        <InlineAlert tone="info" title={tc('console.tenantChange.unavailable')}>
          {tc('console.tenantChange.unavailableHint')}
        </InlineAlert>
      )}
    </ConsolePage>
  );
}

/** Puts what the API refused next to the fields. False if the error is about more. */
function showProblems<Fields extends { reason: string }>(
  form: UseFormReturn<Fields, unknown, Fields>,
  error: unknown,
): boolean {
  if (!(error instanceof ApiError) || error.fields.length === 0) return false;
  if (!error.fields.every(({ field }) => field === 'kind' || field === 'reason')) return false;
  for (const { field, code } of error.fields) {
    const message =
      knownText(`console.change.problems.${code}`) ?? tc('console.change.problems.NOT_VALID');
    form.setError(field as FieldPath<Fields>, { type: 'server', message });
  }
  return true;
}

/** After a change: where the console goes, and what it says. */
function useFinish(tenant: TenantProfile['tenant']) {
  const { person } = useConsole();
  const client = useQueryClient();
  const navigate = useNavigate();
  return async (message: string, requestId?: string) => {
    void client.invalidateQueries({ queryKey: consoleKey(person) });
    showToast(message, 'success');
    await navigate(
      requestId ? `${consoleBase}/approvals/${requestId}` : `${consoleBase}/tenants/${tenant.id}`,
    );
  };
}

function SuspendForm({ tenant }: { tenant: TenantProfile['tenant'] }): ReactNode {
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const finish = useFinish(tenant);
  // No kind is chosen for the person: each has its own consequence.
  const form = useSchemaForm(suspendSchema, {
    kind: '' as (typeof SUSPENSION_KINDS)[number],
    reason: '',
  });
  return (
    <div className="measure stack">
      <Form
        form={form}
        onValid={({ kind, reason: why }) =>
          attempt(async () => {
            let answer;
            try {
              answer = await confirmed(() =>
                apiAsk(
                  'post',
                  ['/api/v1/staff/tenants/{id}/suspend', tenant.id],
                  (body) => typeof body.outcome === 'string',
                  { kind, reason: why },
                ),
              );
            } catch (refused) {
              if (showProblems(form, refused)) return;
              throw refused;
            }
            const requestId = answer.requestId ?? undefined;
            const message = tc(
              requestId
                ? 'console.tenantChange.suspend.requested'
                : 'console.tenantChange.suspend.done',
              { name: tenant.name },
            );
            await finish(message, requestId);
          })
        }
      >
        <RadioGroupField
          name="kind"
          label={tc('console.tenantChange.kind')}
          options={SUSPENSION_KINDS.map((kind) => ({
            value: kind,
            label: tc(`console.tenantChange.kind.${kind}`),
          }))}
        />
        <TextField
          name="reason"
          label={tc('console.change.reason')}
          description={tc('console.tenantChange.reasonHint')}
          autoComplete="off"
        />
        {error !== undefined && <ConsoleRefusal error={error} />}
        <div>
          <Button
            type="submit"
            variant="danger"
            isPending={form.formState.isSubmitting}
            pendingLabel={tc('console.change.saving')}
          >
            {tc('console.tenantChange.suspend.submit')}
          </Button>
        </div>
      </Form>
      {dialog}
    </div>
  );
}

function RestoreForm({ tenant }: { tenant: TenantProfile['tenant'] }): ReactNode {
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const finish = useFinish(tenant);
  const form = useSchemaForm(restoreSchema, { reason: '' });
  return (
    <div className="measure">
      <Form
        form={form}
        onValid={({ reason: why }) =>
          attempt(async () => {
            try {
              await confirmed(() =>
                apiSend('post', ['/api/v1/staff/tenants/{id}/restore', tenant.id], {
                  reason: why,
                }),
              );
            } catch (refused) {
              if (showProblems(form, refused)) return;
              throw refused;
            }
            await finish(tc('console.tenantChange.restore.done', { name: tenant.name }));
          })
        }
      >
        <TextField
          name="reason"
          label={tc('console.change.reason')}
          description={tc('console.tenantChange.reasonHint')}
          autoComplete="off"
        />
        {error !== undefined && <ConsoleRefusal error={error} />}
        <div>
          <Button
            type="submit"
            isPending={form.formState.isSubmitting}
            pendingLabel={tc('console.change.saving')}
          >
            {tc('console.tenantChange.restore.submit')}
          </Button>
        </div>
      </Form>
      {dialog}
    </div>
  );
}
