import { useQuery, useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import type { FieldPath, UseFormReturn } from 'react-hook-form';
import { useNavigate, useParams } from 'react-router';
import * as v from 'valibot';

import { ApiError, apiAsk } from '../../shared/api/client';
import { CheckboxField, RadioGroupField, TextField } from '../../shared/forms/fields';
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
import {
  ACTIVATE_PERMISSION,
  countryName,
  MARKETS_PERMISSION,
  marketStateName,
} from './markets-page';
import { consoleKey, marketQuery, type MarketProfile } from './queries';
import { ConsoleRefusal, ConsoleUnread } from './refusal';
import { useConsole } from './use-console';

/** The API's own limit for a reason. */
const LONGEST_REASON = 1000;

interface Values {
  status: string;
  organizerRegistration: boolean;
  eventPublishing: boolean;
  paidEvents: boolean;
  reason: string;
}

const FIELDS = ['status', 'organizerRegistration', 'eventPublishing', 'paidEvents', 'reason'];

const schema = v.pipe(
  v.object({
    status: v.pipe(v.string(), v.minLength(1, tc('console.marketState.problems.status'))),
    organizerRegistration: v.boolean(),
    eventPublishing: v.boolean(),
    paidEvents: v.boolean(),
    reason: v.pipe(
      v.string(),
      v.trim(),
      v.minLength(1, tc('console.change.problems.reason')),
      v.maxLength(LONGEST_REASON, tc('console.change.problems.TOO_LONG')),
    ),
  }),
  v.forward(
    v.check(
      ({ paidEvents, eventPublishing }) => !paidEvents || eventPublishing,
      tc('console.marketForm.problems.NEEDS_PUBLISHING'),
    ),
    ['paidEvents'],
  ),
);

function problem(code: string): string {
  return (
    knownText(`console.marketState.problems.${code}`) ??
    knownText(`console.marketForm.problems.${code}`) ??
    tc('console.change.problems.NOT_VALID')
  );
}

/** Puts what the API refused next to the fields. False if the error is about more. */
function showProblems(form: UseFormReturn<Values, unknown, Values>, error: unknown): boolean {
  if (!(error instanceof ApiError) || error.fields.length === 0) return false;
  if (!error.fields.every(({ field }) => FIELDS.includes(field))) return false;
  for (const { field, code } of error.fields) {
    form.setError(field as FieldPath<Values>, { type: 'server', message: problem(code) });
  }
  return true;
}

/**
 * How far a market is open, on a page of its own with the reason it needs. Opening
 * further waits for a second person; closing takes effect at once (D-294). The API decides.
 */
export function MarketStatePage(): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(MARKETS_PERMISSION);
  const { data, error, refetch } = useQuery({ ...marketQuery(person, id), enabled: allowed });
  const title = tc('console.marketState.title');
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
  const name = countryName(data.market.country);
  return (
    <ConsolePage title={title} lead={tc('console.marketState.lead', { name })}>
      <p>
        <TextLink to={`${consoleBase}/markets/${data.market.id}`}>
          {tc('console.change.back', { name })}
        </TextLink>
      </p>
      {!may(ACTIVATE_PERMISSION) && (
        <InlineAlert tone="info" title={tc('console.marketState.closeOnly')}>
          {tc('console.marketState.closeOnlyHint')}
        </InlineAlert>
      )}
      {data.requestId ? (
        <InlineAlert tone="info" title={tc('console.market.requestOpen')}>
          <TextLink to={`${consoleBase}/approvals/${data.requestId}`}>
            {tc('console.tenant.requestOpenLink')}
          </TextLink>
        </InlineAlert>
      ) : (
        <StateForm key={data.market.version} profile={data} />
      )}
    </ConsolePage>
  );
}

function StateForm({ profile }: { profile: MarketProfile }): ReactNode {
  const { person } = useConsole();
  const client = useQueryClient();
  const navigate = useNavigate();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const { market, moves } = profile;
  const form = useSchemaForm(schema, {
    status: market.status,
    organizerRegistration: market.organizerRegistration,
    eventPublishing: market.eventPublishing,
    paidEvents: market.paidEvents,
    reason: '',
  });
  const name = countryName(market.country);
  return (
    <div className="measure stack">
      <p>{tc('console.marketState.rule')}</p>
      <Form
        form={form}
        onValid={(values) =>
          attempt(async () => {
            let answer;
            try {
              answer = await confirmed(() =>
                apiAsk(
                  'post',
                  ['/api/v1/staff/markets/{id}/state', market.id],
                  (body) => typeof body.outcome === 'string',
                  { ...values, version: market.version },
                ),
              );
            } catch (refused) {
              if (showProblems(form, refused)) return;
              throw refused;
            }
            void client.invalidateQueries({ queryKey: consoleKey(person) });
            const requestId = answer.requestId ?? undefined;
            showToast(
              tc(requestId ? 'console.marketState.requested' : 'console.marketState.done', {
                name,
              }),
              'success',
            );
            await navigate(
              requestId
                ? `${consoleBase}/approvals/${requestId}`
                : `${consoleBase}/markets/${market.id}`,
            );
          })
        }
      >
        <RadioGroupField
          name="status"
          label={tc('console.markets.state')}
          description={tc('console.marketState.statusHint', {
            state: marketStateName(market.status),
          })}
          options={[market.status, ...moves].map((status) => ({
            value: status,
            label:
              status === market.status
                ? tc('console.marketState.stays', { state: marketStateName(status) })
                : marketStateName(status),
          }))}
        />
        <CheckboxField
          name="organizerRegistration"
          isSwitch
          label={tc('console.market.organizerRegistration')}
          description={tc('console.marketState.organizerRegistrationHint')}
        />
        <CheckboxField
          name="eventPublishing"
          isSwitch
          label={tc('console.market.eventPublishing')}
          description={tc('console.marketState.eventPublishingHint')}
        />
        <CheckboxField
          name="paidEvents"
          isSwitch
          label={tc('console.market.paidEvents')}
          description={tc('console.marketState.paidEventsHint')}
        />
        <TextField
          name="reason"
          label={tc('console.change.reason')}
          description={tc('console.markets.reasonHint')}
          autoComplete="off"
        />
        {error !== undefined && <ConsoleRefusal error={error} />}
        <div>
          <Button
            type="submit"
            isPending={form.formState.isSubmitting}
            pendingLabel={tc('console.change.saving')}
          >
            {tc('console.marketState.submit')}
          </Button>
        </div>
      </Form>
      {dialog}
    </div>
  );
}
