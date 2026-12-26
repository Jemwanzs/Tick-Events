import { useQuery, useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useNavigate, useParams } from 'react-router';
import type { FieldPath, UseFormReturn } from 'react-hook-form';
import * as v from 'valibot';

import { ApiError, apiAsk, apiSend } from '../../shared/api/client';
import { CheckboxGroupField, TextField } from '../../shared/forms/fields';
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
import { ConsolePage, NotAllowed, staffRoleName } from './console-page';
import { consoleKey, staffMemberQuery, type StaffMember } from './queries';
import { ConsoleRefusal, ConsoleUnread } from './refusal';
import { MANAGE_PERMISSION } from './staff-invitations';
import { rolesText, STAFF_PERMISSION } from './staff-page';
import { useConsole } from './use-console';
import { NEEDS_APPROVAL, ROLES } from './words';

/** The API's own limit for a reason. */
const LONGEST_REASON = 1000;

const reason = v.pipe(
  v.string(),
  v.trim(),
  v.minLength(1, tc('console.change.problems.reason')),
  v.maxLength(LONGEST_REASON, tc('console.invite.problems.tooLong')),
);
const reasonOnly = v.object({ reason });
const withRoles = v.object({ roles: v.array(v.string()), reason });

type Step = 'roles' | 'suspend' | 'restore' | 'end-sessions';
type Words = 'roles' | 'suspend' | 'restore' | 'endSessions';

const words: Record<Step, Words> = {
  roles: 'roles',
  suspend: 'suspend',
  restore: 'restore',
  'end-sessions': 'endSessions',
};

/** What the console offers to do to a staff member's access, and to whom (D-193, D-194). */
export function memberSteps(
  member: StaffMember,
  { person, owner }: { person: string; owner: boolean },
): Step[] {
  // Nobody changes their own access; only an owner suspends or restores another owner.
  if (member.id === person) return [];
  const ownerOnly = member.roles.includes('platform_owner') && !owner;
  const steps: Step[] = ['roles'];
  if (!ownerOnly) steps.push(member.suspended ? 'restore' : 'suspend');
  steps.push('end-sessions');
  return steps;
}

export function MemberRolesPage(): ReactNode {
  return <MemberChange step="roles" />;
}

export function SuspendPage(): ReactNode {
  return <MemberChange step="suspend" />;
}

export function RestorePage(): ReactNode {
  return <MemberChange step="restore" />;
}

export function EndSessionsPage(): ReactNode {
  return <MemberChange step="end-sessions" />;
}

/**
 * One change to a staff member's access, on a page of its own with the reason it needs,
 * so that a stray press changes nothing. Shown only where the console would offer it;
 * the API decides.
 */
function MemberChange({ step }: { step: Step }): ReactNode {
  const { may, person, access } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(STAFF_PERMISSION) && may(MANAGE_PERMISSION);
  const { data, error, refetch } = useQuery({ ...staffMemberQuery(person, id), enabled: allowed });
  const word = words[step];
  const title = tc(`console.change.${word}.title`);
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
  const owner = access.roles.includes('platform_owner');
  const offered = memberSteps(data, { person, owner }).includes(step);
  return (
    <ConsolePage title={title} lead={tc(`console.change.${word}.lead`, { name: data.name })}>
      <p>
        <TextLink to={`${consoleBase}/staff/${data.id}`}>
          {tc('console.change.back', { name: data.name })}
        </TextLink>
      </p>
      {offered ? (
        step === 'roles' ? (
          <RolesForm member={data} owner={owner} />
        ) : (
          <ReasonForm member={data} step={step} />
        )
      ) : (
        <InlineAlert tone="info" title={tc(`console.change.unavailable`)}>
          {tc('console.change.unavailableHint')}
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
  if (!error.fields.every(({ field }) => field === 'roles' || field === 'reason')) return false;
  for (const { field, code } of error.fields) {
    const message =
      knownText(`console.change.problems.${code}`) ?? tc('console.invite.problems.NOT_VALID');
    form.setError(field as FieldPath<Fields>, { type: 'server', message });
  }
  return true;
}

/** After a change: where the console goes, and what it says. */
function useFinish(member: StaffMember) {
  const { person } = useConsole();
  const client = useQueryClient();
  const navigate = useNavigate();
  return async (word: Words, requestId?: string) => {
    void client.invalidateQueries({ queryKey: consoleKey(person) });
    if (requestId) {
      showToast(tc(`console.change.${word}.requested`, { name: member.name }), 'success');
      await navigate(`${consoleBase}/approvals/${requestId}`);
    } else {
      showToast(tc(`console.change.${word}.done`, { name: member.name }), 'success');
      await navigate(`${consoleBase}/staff/${member.id}`);
    }
  };
}

function RolesForm({ member, owner }: { member: StaffMember; owner: boolean }): ReactNode {
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const finish = useFinish(member);
  const form = useSchemaForm(withRoles, { roles: [...member.roles], reason: '' });
  // Only a platform owner changes the owner role (D-193). For anyone else it stays as it is.
  const keepOwner = !owner && member.roles.includes('platform_owner');
  const offered = ROLES.filter((role) => role !== 'platform_owner' || owner);
  const option = (role: string) => ({ value: role, label: staffRoleName(role) });
  return (
    <div className="measure stack">
      <p>{tc('console.change.roles.now', { roles: rolesText(member) })}</p>
      <Form
        form={form}
        onValid={({ roles, reason: why }) =>
          attempt(async () => {
            const chosen = keepOwner ? ['platform_owner', ...roles] : roles;
            let answer;
            try {
              answer = await confirmed(() =>
                apiAsk(
                  'post',
                  ['/api/v1/staff/members/{id}/roles', member.id],
                  (body) => typeof body.outcome === 'string',
                  { roles: chosen, reason: why },
                ),
              );
            } catch (refused) {
              if (showProblems(form, refused)) return;
              throw refused;
            }
            await finish('roles', answer.requestId ?? undefined);
          })
        }
      >
        <CheckboxGroupField
          name="roles"
          label={tc('console.staff.roles')}
          description={tc(
            keepOwner ? 'console.change.roles.ownerKept' : 'console.change.roles.hint',
          )}
          groups={[
            {
              label: tc('console.change.roles.atOnce'),
              options: offered.filter((role) => !NEEDS_APPROVAL.includes(role)).map(option),
            },
            {
              label: tc('console.change.roles.withApproval'),
              options: offered.filter((role) => NEEDS_APPROVAL.includes(role)).map(option),
            },
          ]}
        />
        <TextField
          name="reason"
          label={tc('console.change.reason')}
          description={tc('console.change.reasonHint')}
          autoComplete="off"
        />
        {error !== undefined && <ConsoleRefusal error={error} />}
        <div>
          <Button
            type="submit"
            isPending={form.formState.isSubmitting}
            pendingLabel={tc('console.change.saving')}
          >
            {tc('console.change.roles.submit')}
          </Button>
        </div>
      </Form>
      {dialog}
    </div>
  );
}

function ReasonForm({
  member,
  step,
}: {
  member: StaffMember;
  step: Exclude<Step, 'roles'>;
}): ReactNode {
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const finish = useFinish(member);
  const form = useSchemaForm(reasonOnly, { reason: '' });
  const word = words[step];
  const send = async (why: string): Promise<string | undefined> => {
    const body = { reason: why };
    switch (step) {
      case 'suspend':
        await apiSend('post', ['/api/v1/staff/members/{id}/suspend', member.id], body);
        return undefined;
      case 'end-sessions':
        await apiSend('post', ['/api/v1/staff/members/{id}/end-sessions', member.id], body);
        return undefined;
      case 'restore': {
        const answer = await apiAsk(
          'post',
          ['/api/v1/staff/members/{id}/restore', member.id],
          (reply) => typeof reply.outcome === 'string',
          body,
        );
        return answer.requestId ?? undefined;
      }
    }
  };
  return (
    <div className="measure">
      <Form
        form={form}
        onValid={({ reason: why }) =>
          attempt(async () => {
            let requestId;
            try {
              requestId = await confirmed(() => send(why));
            } catch (refused) {
              if (showProblems(form, refused)) return;
              throw refused;
            }
            await finish(word, requestId);
          })
        }
      >
        <TextField
          name="reason"
          label={tc('console.change.reason')}
          description={tc('console.change.reasonHint')}
          autoComplete="off"
        />
        {error !== undefined && <ConsoleRefusal error={error} />}
        <div>
          <Button
            type="submit"
            variant={step === 'restore' ? 'primary' : 'danger'}
            isPending={form.formState.isSubmitting}
            pendingLabel={tc('console.change.saving')}
          >
            {tc(`console.change.${word}.submit`)}
          </Button>
        </div>
      </Form>
      {dialog}
    </div>
  );
}
