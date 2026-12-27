import { useQuery, useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useNavigate, useParams } from 'react-router';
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
import { useIdentityCheck } from '../account/security/identity-check';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { PEOPLE_PERMISSION } from './people-page';
import { consoleKey, personQuery, type PersonSummary } from './queries';
import { ConsoleRefusal, ConsoleUnread } from './refusal';
import { useConsole } from './use-console';

export const RESTRICT_PERMISSION = 'platform.users.restrict';

/** The API's own limit for a reason. */
const LONGEST_REASON = 1000;

type Step = 'restrict' | 'restore' | 'signOut';

const schema = v.object({
  reason: v.pipe(
    v.string(),
    v.trim(),
    v.minLength(1, tc('console.change.problems.reason')),
    v.maxLength(LONGEST_REASON, tc('console.change.problems.TOO_LONG')),
  ),
});

/** What may be done to an account now, as the API would allow it. Staff accounts are changed under Staff. */
export function personSteps(person: PersonSummary, may: (permission: string) => boolean): Step[] {
  if (person.staff || !may(RESTRICT_PERMISSION)) return [];
  if (person.state === 'active') return ['restrict', 'signOut'];
  if (person.state === 'restricted') return ['restore'];
  return [];
}

export function RestrictPersonPage(): ReactNode {
  return <PersonChange step="restrict" />;
}

export function RestorePersonPage(): ReactNode {
  return <PersonChange step="restore" />;
}

export function SignOutPersonPage(): ReactNode {
  return <PersonChange step="signOut" />;
}

/**
 * Restricting an account, restoring it or signing it out everywhere, on a page of its
 * own with the reason it needs, so that a stray press changes nothing (D-292). The
 * account's workspace memberships are not touched. The API decides.
 */
function PersonChange({ step }: { step: Step }): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(PEOPLE_PERMISSION) && may(RESTRICT_PERMISSION);
  const { data, error, refetch } = useQuery({ ...personQuery(person, id), enabled: allowed });
  const title = tc(`console.personChange.${step}.title`);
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
  const subject = data.person;
  const offered = personSteps(subject, may).includes(step);
  return (
    <ConsolePage
      title={title}
      lead={tc(`console.personChange.${step}.lead`, { name: subject.name })}
    >
      <p>
        <TextLink to={`${consoleBase}/people/${subject.id}`}>
          {tc('console.change.back', { name: subject.name })}
        </TextLink>
      </p>
      {offered ? (
        <ChangeForm step={step} subject={subject} />
      ) : (
        <InlineAlert tone="info" title={tc('console.personChange.unavailable')}>
          {tc('console.personChange.unavailableHint')}
        </InlineAlert>
      )}
    </ConsolePage>
  );
}

function ChangeForm({ step, subject }: { step: Step; subject: PersonSummary }): ReactNode {
  const { person } = useConsole();
  const client = useQueryClient();
  const navigate = useNavigate();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(schema, { reason: '' });
  const ended = (body: { sessions?: unknown }) => typeof body.sessions === 'number';
  const send = (reason: string): Promise<unknown> => {
    switch (step) {
      case 'restrict':
        return apiAsk('post', ['/api/v1/staff/people/{id}/restrict', subject.id], ended, {
          reason,
        });
      case 'signOut':
        return apiAsk('post', ['/api/v1/staff/people/{id}/sign-out', subject.id], ended, {
          reason,
        });
      case 'restore':
        return apiSend('post', ['/api/v1/staff/people/{id}/restore', subject.id], { reason });
    }
  };
  return (
    <div className="measure stack">
      <Form
        form={form}
        onValid={({ reason }) =>
          attempt(async () => {
            try {
              await confirmed(() => send(reason));
            } catch (refused) {
              if (refused instanceof ApiError) {
                void client.invalidateQueries({ queryKey: consoleKey(person) });
                const problem = refused.fields.find(({ field }) => field === 'reason');
                if (problem) {
                  form.setError('reason', {
                    type: 'server',
                    message:
                      knownText(`console.change.problems.${problem.code}`) ??
                      tc('console.change.problems.NOT_VALID'),
                  });
                  return;
                }
              }
              throw refused;
            }
            void client.invalidateQueries({ queryKey: consoleKey(person) });
            showToast(tc(`console.personChange.${step}.done`, { name: subject.name }), 'success');
            await navigate(`${consoleBase}/people/${subject.id}`);
          })
        }
      >
        <TextField
          name="reason"
          label={tc('console.change.reason')}
          description={tc('console.personChange.reasonHint')}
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
            {tc(`console.personChange.${step}.submit`)}
          </Button>
        </div>
      </Form>
      {dialog}
    </div>
  );
}
