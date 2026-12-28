import { parseDate, toZoned, today } from '@internationalized/date';
import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useParams } from 'react-router';

import { ApiError, apiAsk, apiSend } from '../../shared/api/client';
import { t } from '../../shared/i18n';
import { knownText, tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { Dialog } from '../../shared/ui/dialog';
import { CreditCard } from '../../shared/ui/icons';
import { TextLink } from '../../shared/ui/link';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { Moment, useOwnTimeZone } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { entitlementName } from './plan-version-page';
import { billingName } from './plans-page';
import {
  workspacePlanQuery,
  type EntitlementAnswer,
  type PlanOffer,
  type SubscriptionRecord,
  type WorkspacePlan,
} from './queries';
import { ConsoleUnread } from './refusal';
import { ReasonInput } from './register-form';
import { NothingBilledYet, SUBSCRIPTIONS_MANAGE, SubscriptionState } from './subscriptions-page';
import { useChange } from './use-change';
import { useConsole } from './use-console';
import { currencyName } from './words';

/** A refusal of one field, in words. */
export function subscriptionProblem(field: string, code: string): string {
  return (
    knownText(`console.subscription.problems.${field}.${code}`) ??
    knownText(`console.registers.problems.${code}`) ??
    tc('console.change.problems.NOT_VALID')
  );
}

/** The first moment of a day in a time zone, as the API takes instants. */
function dayStart(date: string, timeZone: string): string | undefined {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) return undefined;
  try {
    return toZoned(parseDate(date), timeZone).toDate().toISOString();
  } catch {
    return undefined;
  }
}

/** Whether a subscription is in force at `at`, or yet to start. */
function isOpen(row: SubscriptionRecord, at: string): boolean {
  return !row.endsAt || row.endsAt > at || row.startsAt > at;
}

/** The plan of one workspace: what is in force, what it includes and every subscription. */
export function WorkspacePlanPage(): ReactNode {
  const { may, person } = useConsole();
  const { tenant = '' } = useParams();
  const allowed = may(SUBSCRIPTIONS_MANAGE);
  const { data, error, refetch } = useQuery({
    ...workspacePlanQuery(person, tenant),
    enabled: allowed,
  });
  if (!allowed) {
    return (
      <ConsolePage title={tc('console.menu.subscriptions')}>
        <NotAllowed />
      </ConsolePage>
    );
  }
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    return (
      <ConsolePage title={tc('console.menu.subscriptions')}>
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      </ConsolePage>
    );
  }
  const inForce = data.subscriptions.find(({ id }) => id === data.entitlements.subscriptionId);
  return (
    <ConsolePage
      title={tc('console.subscription.title', { name: data.tenantName })}
      actions={<AssignAction plan={data} />}
    >
      <p>
        <TextLink to={`${consoleBase}/subscriptions`}>{tc('console.subscription.back')}</TextLink>
        {' · '}
        <TextLink to={`${consoleBase}/tenants/${data.tenantId}`}>
          {tc('console.subscription.organizer')}
        </TextLink>
      </p>
      <NothingBilledYet />
      <section className="stack" aria-labelledby="plan-in-force">
        <h2 id="plan-in-force">{tc('console.subscription.inForce')}</h2>
        {inForce ? (
          <>
            {data.entitlements.trialEnded && (
              <InlineAlert tone="warning" title={tc('console.subscription.trialEnded')}>
                {tc('console.subscription.trialEndedHint')}
              </InlineAlert>
            )}
            <Facts row={inForce} />
          </>
        ) : (
          <InlineAlert tone="info" title={tc('console.subscription.noPlanTitle')}>
            {tc('console.subscription.noPlanHint')}
          </InlineAlert>
        )}
      </section>
      <section className="stack" aria-labelledby="plan-includes">
        <h2 id="plan-includes">{tc('console.subscription.includes')}</h2>
        <p>{tc('console.subscription.includesHint')}</p>
        <Includes items={data.entitlements.items} limited={inForce !== undefined} />
      </section>
      <section className="stack" aria-labelledby="plan-every">
        <h2 id="plan-every">{tc('console.subscription.history')}</h2>
        {data.subscriptions.length === 0 ? (
          <EmptyState icon={CreditCard} title={tc('console.subscription.historyEmpty')} level={3} />
        ) : (
          <ul className="stack">
            {data.subscriptions.map((row) => (
              <li key={row.id} className="stack">
                <h3>
                  {tc('console.subscriptions.planVersion', {
                    name: row.planName,
                    number: row.versionNumber,
                  })}
                </h3>
                <Facts row={row} />
                {isOpen(row, data.at) && <RowActions plan={data} row={row} />}
              </li>
            ))}
          </ul>
        )}
      </section>
    </ConsolePage>
  );
}

function Facts({ row }: { row: SubscriptionRecord }): ReactNode {
  return (
    <DescriptionList
      items={[
        { label: tc('console.registers.status'), value: <SubscriptionState status={row.status} /> },
        {
          label: tc('console.subscriptions.plan'),
          value: (
            <TextLink to={`${consoleBase}/plans/${row.planId}/versions/${row.planVersionId}`}>
              {tc('console.subscriptions.planVersion', {
                name: row.planName,
                number: row.versionNumber,
              })}
            </TextLink>
          ),
        },
        { label: tc('console.plans.billing'), value: billingName(row.billing) },
        {
          label: tc('console.subscription.currency'),
          value: row.currency
            ? tc('console.currencies.named', {
                code: row.currency,
                name: currencyName(row.currency),
              })
            : tc('console.subscription.noCurrency'),
        },
        { label: tc('console.subscription.starts'), value: <Moment at={row.startsAt} /> },
        {
          label: tc('console.subscription.trialEnds'),
          value: row.trialEndsAt ? <Moment at={row.trialEndsAt} /> : undefined,
        },
        {
          label: tc('console.subscription.renews'),
          value: row.renewsAt ? <Moment at={row.renewsAt} /> : undefined,
        },
        {
          label: tc('console.subscription.ends'),
          value: row.endsAt ? <Moment at={row.endsAt} /> : tc('console.subscription.noEnd'),
        },
      ]}
    />
  );
}

/** What the entitlement service answers for each key, in words. */
function Includes({
  items,
  limited,
}: {
  items: readonly EntitlementAnswer[];
  limited: boolean;
}): ReactNode {
  return (
    <DescriptionList
      items={items.map(({ key, kind, included, quantity }) => ({
        label: entitlementName(key),
        value: !limited
          ? tc('console.subscription.notLimited')
          : !included
            ? tc('console.plan.notIncluded')
            : kind !== 'limit'
              ? tc('console.plan.included')
              : quantity === undefined || quantity === null
                ? tc('console.plan.noLimit')
                : tc('console.plan.upTo', { count: quantity }),
      }))}
    />
  );
}

function AssignAction({ plan }: { plan: WorkspacePlan }): ReactNode {
  const [open, setOpen] = useState(false);
  if (plan.tenantState === 'closed') return null;
  return (
    <>
      <Button
        onClick={() => {
          setOpen(true);
        }}
      >
        {tc('console.subscription.assign')}
      </Button>
      <Dialog title={tc('console.subscription.assign')} isOpen={open} onOpenChange={setOpen}>
        {(close) => <AssignForm plan={plan} onDone={close} />}
      </Dialog>
    </>
  );
}

function offerLabel(offer: PlanOffer): string {
  return tc('console.subscription.offerOption', {
    name: offer.name,
    reference: offer.reference,
    number: offer.number,
    billing: billingName(offer.billing),
  });
}

/** Lists every fault the server named, once each. */
function faultsOf(refused: ApiError): string {
  return refused.fields
    .map(({ field, code }) => subscriptionProblem(field, code))
    .filter((text, index, all) => all.indexOf(text) === index)
    .join(' ');
}

function AssignForm({ plan, onDone }: { plan: WorkspacePlan; onDone: () => void }): ReactNode {
  const timeZone = useOwnTimeZone();
  const { run, isBusy, problem, identity } = useChange();
  const [versionId, setVersionId] = useState(plan.offers[0]?.versionId ?? '');
  const offer = plan.offers.find((one) => one.versionId === versionId);
  const [currency, setCurrency] = useState('');
  const [starts, setStarts] = useState('');
  const [renews, setRenews] = useState('');
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  const tomorrow = today(timeZone).add({ days: 1 }).toString();
  const currencies = offer?.currencies ?? [];
  const chosenCurrency = currencies.includes(currency) ? currency : (currencies[0] ?? '');
  if (plan.offers.length === 0) {
    return (
      <EmptyState icon={CreditCard} title={tc('console.subscription.noOffers')} level={3}>
        {tc('console.subscription.noOffersHint')}
      </EmptyState>
    );
  }
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const startsAt = starts ? dayStart(starts, timeZone) : undefined;
        const renewsAt = renews ? dayStart(renews, timeZone) : undefined;
        const missing = !offer
          ? 'console.subscription.problems.planVersionId.REQUIRED'
          : (starts && !startsAt) || (renews && !renewsAt)
            ? 'console.subscription.problems.date'
            : !reason.trim()
              ? 'console.change.problems.reason'
              : undefined;
        if (missing) {
          setFault(tc(missing));
          return;
        }
        setFault(undefined);
        void run(
          async () => {
            try {
              await apiAsk(
                'post',
                ['/api/v1/staff/subscriptions/{tenant}', plan.tenantId],
                (body) => typeof body.id === 'string',
                {
                  planVersionId: versionId,
                  currency: chosenCurrency || null,
                  startsAt: startsAt ?? null,
                  renewsAt: renewsAt ?? null,
                  reason: reason.trim(),
                },
              );
              return true;
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                setFault(faultsOf(refused));
                return false;
              }
              throw refused;
            }
          },
          () => tc('console.subscription.assigned', { name: plan.tenantName }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      <p>{tc('console.subscription.assignLead')}</p>
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <div className="field">
        <label className="field-label" htmlFor="subscription-offer">
          {tc('console.subscription.offer')}
        </label>
        <select
          id="subscription-offer"
          className="select"
          value={versionId}
          onChange={(event) => {
            setVersionId(event.target.value);
          }}
        >
          {plan.offers.map((one) => (
            <option key={one.versionId} value={one.versionId}>
              {offerLabel(one)}
            </option>
          ))}
        </select>
      </div>
      {offer && offer.trialDays > 0 && (
        <p>{tc('console.subscription.trialNote', { count: offer.trialDays })}</p>
      )}
      <div className="field">
        <label className="field-label" htmlFor="subscription-currency">
          {tc('console.subscription.currency')}
        </label>
        {currencies.length > 0 ? (
          <select
            id="subscription-currency"
            className="select"
            value={chosenCurrency}
            onChange={(event) => {
              setCurrency(event.target.value);
            }}
          >
            {currencies.map((code) => (
              <option key={code} value={code}>
                {tc('console.currencies.named', { code, name: currencyName(code) })}
              </option>
            ))}
          </select>
        ) : (
          <p id="subscription-currency">{tc('console.subscription.noCurrency')}</p>
        )}
      </div>
      <div className="field">
        <label className="field-label" htmlFor="subscription-starts">
          {tc('console.subscription.startsOn')}{' '}
          <span className="field-optional">{t('forms.optional')}</span>
        </label>
        <p className="field-description" id="subscription-starts-hint">
          {tc('console.subscription.startsOnHint')}
        </p>
        <input
          id="subscription-starts"
          className="input"
          type="date"
          min={tomorrow}
          aria-describedby="subscription-starts-hint"
          value={starts}
          onChange={(event) => {
            setStarts(event.target.value);
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="subscription-renews">
          {tc('console.subscription.renewsOn')}{' '}
          <span className="field-optional">{t('forms.optional')}</span>
        </label>
        <p className="field-description" id="subscription-renews-hint">
          {tc('console.subscription.renewsOnHint')}
        </p>
        <input
          id="subscription-renews"
          className="input"
          type="date"
          min={tomorrow}
          aria-describedby="subscription-renews-hint"
          value={renews}
          onChange={(event) => {
            setRenews(event.target.value);
          }}
        />
      </div>
      <ReasonInput id="subscription-assign-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.subscription.assignSubmit')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

type Step = 'extend' | 'end' | 'cancel';

function RowActions({ plan, row }: { plan: WorkspacePlan; row: SubscriptionRecord }): ReactNode {
  const [open, setOpen] = useState<Step>();
  const titles: Record<Step, string> = {
    extend: tc('console.subscription.extend'),
    end: tc('console.subscription.end'),
    cancel: tc('console.subscription.cancel'),
  };
  const steps: Step[] = [];
  if (row.status === 'trial') steps.push('extend');
  if (row.status === 'trial' && row.startsAt <= plan.at) steps.push('end');
  if (row.status !== 'cancelled' && row.status !== 'expired') steps.push('cancel');
  if (steps.length === 0) return null;
  return (
    <div className="cluster">
      {steps.map((step) => (
        <Button
          key={step}
          variant="secondary"
          onClick={() => {
            setOpen(step);
          }}
        >
          {titles[step]}
        </Button>
      ))}
      <Dialog
        title={open ? titles[open] : ''}
        isOpen={open !== undefined}
        onOpenChange={(isOpen) => {
          if (!isOpen) setOpen(undefined);
        }}
      >
        {(close) => open && <StepForm plan={plan} row={row} step={open} onDone={close} />}
      </Dialog>
    </div>
  );
}

function StepForm({
  plan,
  row,
  step,
  onDone,
}: {
  plan: WorkspacePlan;
  row: SubscriptionRecord;
  step: Step;
  onDone: () => void;
}): ReactNode {
  const timeZone = useOwnTimeZone();
  const { run, isBusy, problem, identity } = useChange();
  const [days, setDays] = useState('');
  const [ends, setEnds] = useState('');
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  const name = tc('console.subscriptions.planVersion', {
    name: row.planName,
    number: row.versionNumber,
  });
  const started = row.startsAt <= plan.at;
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const count = Number(days);
        const endsAt = ends ? dayStart(ends, timeZone) : undefined;
        const missing =
          step === 'extend' && !(Number.isInteger(count) && count >= 1 && count <= 90)
            ? 'console.subscription.problems.days.OUT_OF_RANGE'
            : step === 'cancel' && ends && !endsAt
              ? 'console.subscription.problems.date'
              : !reason.trim()
                ? 'console.change.problems.reason'
                : undefined;
        if (missing) {
          setFault(tc(missing));
          return;
        }
        setFault(undefined);
        const body =
          step === 'extend'
            ? { version: row.version, days: count, reason: reason.trim() }
            : step === 'cancel'
              ? { version: row.version, endsAt: endsAt ?? null, reason: reason.trim() }
              : { version: row.version, reason: reason.trim() };
        void run(
          async () => {
            try {
              await apiSend(
                'post',
                step === 'extend'
                  ? [
                      '/api/v1/staff/subscriptions/{tenant}/{id}/extend-trial',
                      plan.tenantId,
                      row.id,
                    ]
                  : step === 'end'
                    ? ['/api/v1/staff/subscriptions/{tenant}/{id}/end-trial', plan.tenantId, row.id]
                    : ['/api/v1/staff/subscriptions/{tenant}/{id}/cancel', plan.tenantId, row.id],
                body,
              );
              return true;
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                setFault(faultsOf(refused));
                return false;
              }
              throw refused;
            }
          },
          () => tc(`console.subscription.${step}Done`, { name }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      <p>
        {tc(
          step === 'cancel' && !started
            ? 'console.subscription.cancelScheduledLead'
            : `console.subscription.${step}Lead`,
          { name },
        )}
      </p>
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      {step === 'extend' && (
        <div className="field">
          <label className="field-label" htmlFor="subscription-days">
            {tc('console.subscription.days')}
          </label>
          <p className="field-description" id="subscription-days-hint">
            {tc('console.subscription.daysHint')}
          </p>
          <input
            id="subscription-days"
            className="input"
            inputMode="numeric"
            autoComplete="off"
            aria-describedby="subscription-days-hint"
            value={days}
            onChange={(event) => {
              setDays(event.target.value.replace(/\D/g, '').slice(0, 2));
            }}
          />
        </div>
      )}
      {step === 'cancel' && started && (
        <div className="field">
          <label className="field-label" htmlFor="subscription-ends">
            {tc('console.subscription.endsOn')}{' '}
            <span className="field-optional">{t('forms.optional')}</span>
          </label>
          <p className="field-description" id="subscription-ends-hint">
            {tc('console.subscription.endsOnHint')}
          </p>
          <input
            id="subscription-ends"
            className="input"
            type="date"
            min={today(timeZone).add({ days: 1 }).toString()}
            aria-describedby="subscription-ends-hint"
            value={ends}
            onChange={(event) => {
              setEnds(event.target.value);
            }}
          />
        </div>
      )}
      <ReasonInput id={`subscription-${step}-reason`} value={reason} onChange={setReason} />
      <div>
        <Button
          type="submit"
          variant={step === 'cancel' ? 'danger' : 'primary'}
          isPending={isBusy}
          pendingLabel={tc('console.change.saving')}
        >
          {tc(`console.subscription.${step}Submit`)}
        </Button>
      </div>
      {identity}
    </form>
  );
}
