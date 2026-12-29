import { today } from '@internationalized/date';
import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useNavigate } from 'react-router';

import { ApiError, apiAsk } from '../../shared/api/client';
import { formatMoney, parseMoney } from '../../shared/forms/money';
import { formatPercent, parsePercent } from '../../shared/forms/percent';
import { currentLocale, t } from '../../shared/i18n';
import { knownText, tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Button } from '../../shared/ui/button';
import { Dialog } from '../../shared/ui/dialog';
import { BadgePercent } from '../../shared/ui/icons';
import { TextLink } from '../../shared/ui/link';
import { StatusBadge, type StatusTone } from '../../shared/ui/status-badge';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { Moment, useOwnTimeZone } from '../account/security/moment';
import { Choices, dayStart, WorkspacePicker } from './choice-fields';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { DISCOUNTS_REQUEST, mayReadDiscounts } from './discount-rights';
import { discountsQuery, plansQuery, type DiscountEntry } from './queries';
import { ConsoleUnread } from './refusal';
import { ReasonInput } from './register-form';
import { useChange } from './use-change';
import { useConsole } from './use-console';
import { regionName } from './words';

const tones: Partial<Record<string, StatusTone>> = {
  pending: 'warning',
  scheduled: 'info',
  in_force: 'success',
};

/** Where a discount stands, in words and never by colour alone. */
export function DiscountState({ state }: { state: string }): ReactNode {
  return (
    <StatusBadge tone={tones[state] ?? 'neutral'}>
      {knownText(`console.discount.state.${state}`) ?? tc('console.discount.state.other')}
    </StatusBadge>
  );
}

/** What a discount takes off: a percentage or an amount in its currency. */
export function discountValue(entry: DiscountEntry): string {
  const locale = currentLocale();
  if (typeof entry.basisPoints === 'number') return formatPercent(entry.basisPoints, locale);
  if (typeof entry.amount === 'number' && entry.currency) {
    return formatMoney(entry.amount, entry.currency, locale);
  }
  return '–';
}

/** What it is taken off, in words. */
export function appliesName(applies: string): string {
  return knownText(`console.quote.applies.${applies}`) ?? applies;
}

/** Who a discount is for: a workspace or a country, and the plan when it names one. */
export function discountFor(entry: DiscountEntry): string {
  const who = entry.tenantName ?? (entry.country ? regionName(entry.country) : undefined);
  const plan = entry.planReference;
  if (who && plan) return tc('console.discount.forOnPlan', { who, plan });
  if (who) return who;
  return plan ? tc('console.discount.forPlan', { plan }) : '–';
}

/** A refusal of one field, in words. */
export function discountProblem(refused: ApiError): string {
  const [first] = refused.fields;
  const field = first?.field ?? '';
  const code = first?.code ?? '';
  return (
    knownText(`console.discount.problems.${field}.${code}`) ??
    knownText(`console.registers.problems.${code}`) ??
    tc('console.change.problems.NOT_VALID')
  );
}

export function DiscountsPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.menu.discounts')} lead={tc('console.discounts.lead')}>
      {mayReadDiscounts(may) ? <Register /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Register(): ReactNode {
  const { person, may } = useConsole();
  const { data, error, refetch } = useQuery(discountsQuery(person));
  const [adding, setAdding] = useState(false);
  const columns: readonly Column<DiscountEntry>[] = [
    {
      id: 'reference',
      header: tc('console.discounts.reference'),
      role: 'identifier',
      cell: ({ id, reference }) => (
        <TextLink to={`${consoleBase}/discounts/${id}`}>
          <code>{reference}</code>
        </TextLink>
      ),
    },
    {
      id: 'state',
      header: tc('console.registers.status'),
      role: 'status',
      cell: ({ state }) => <DiscountState state={state} />,
    },
    {
      id: 'value',
      header: tc('console.discounts.value'),
      role: 'value',
      cell: (entry) => discountValue(entry),
    },
    {
      id: 'applies',
      header: tc('console.quote.applies'),
      cell: ({ applies }) => appliesName(applies),
    },
    {
      id: 'for',
      header: tc('console.discounts.for'),
      priority: true,
      cell: (entry) => discountFor(entry),
    },
    {
      id: 'starts',
      header: tc('console.discounts.starts'),
      cell: ({ startsAt }) => <Moment at={startsAt} />,
    },
    {
      id: 'ends',
      header: tc('console.discounts.ends'),
      cell: ({ endsAt }) => (endsAt ? <Moment at={endsAt} /> : tc('console.discounts.noEnd')),
    },
  ];
  return (
    <>
      <InlineAlert tone="info" title={tc('console.discounts.secondPerson')}>
        {tc('console.discounts.secondPersonHint')}
      </InlineAlert>
      {may(DISCOUNTS_REQUEST) && (
        <div>
          <Button
            isDisabled={!data}
            onClick={() => {
              setAdding(true);
            }}
          >
            {tc('console.discounts.add')}
          </Button>
        </div>
      )}
      <DataRegister
        label={tc('console.discounts.register')}
        rows={data?.items ?? []}
        rowKey={({ id }) => id}
        rowLabel={({ reference }) => tc('console.discounts.rowLabel', { reference })}
        columns={columns}
        error={
          !data && (
            <ConsoleUnread
              error={error}
              onRetry={() => {
                void refetch();
              }}
            />
          )
        }
        empty={<EmptyState icon={BadgePercent} title={tc('console.discounts.none')} />}
      />
      <Dialog title={tc('console.discounts.add')} isOpen={adding} onOpenChange={setAdding}>
        {(close) => <AddForm onDone={close} />}
      </Dialog>
    </>
  );
}

type Applies = 'subscription' | 'ticket_fee';
type Kind = 'percent' | 'amount';
type Whom = 'plan' | 'workspace' | 'country';

/** Checks what the API would refuse anyway, so that the common mistakes show at once. */
function missingOf(fields: {
  reference: string;
  description: string;
  value: number | undefined;
  currency: string;
  kind: Kind;
  whom: Whom;
  plan: string;
  tenantId: string;
  country: string;
  starts: string | undefined;
  later: boolean;
  priority: number;
  usesLimit: number | null | undefined;
  reason: string;
}) {
  if (!fields.reference) return 'console.discounts.missing.reference';
  if (!fields.description) return 'console.discounts.missing.description';
  if (fields.kind === 'amount' && !/^[A-Z]{3}$/.test(fields.currency)) {
    return 'console.discounts.missing.currency';
  }
  if (fields.value === undefined || fields.value <= 0) return 'console.discounts.missing.value';
  if (fields.whom === 'plan' && !fields.plan) return 'console.discounts.missing.plan';
  if (fields.whom === 'workspace' && !fields.tenantId) return 'console.discounts.missing.workspace';
  if (fields.whom === 'country' && !fields.country) return 'console.discounts.missing.country';
  if (fields.later && !fields.starts) return 'console.discounts.missing.day';
  if (!Number.isInteger(fields.priority) || fields.priority < 0 || fields.priority > 1000) {
    return 'console.discounts.missing.priority';
  }
  if (fields.usesLimit === undefined) return 'console.discounts.missing.usesLimit';
  if (!fields.reason) return 'console.change.problems.reason';
  return undefined;
}

function AddForm({ onDone }: { onDone: () => void }): ReactNode {
  const navigate = useNavigate();
  const locale = currentLocale();
  const timeZone = useOwnTimeZone();
  const { person } = useConsole();
  const { data: plans } = useQuery(plansQuery(person));
  const { run, isBusy, problem, identity } = useChange();
  const [reference, setReference] = useState('');
  const [description, setDescription] = useState('');
  const [applies, setApplies] = useState<Applies>('subscription');
  const [kind, setKind] = useState<Kind>('percent');
  const [value, setValue] = useState('');
  const [currency, setCurrency] = useState('');
  const [whom, setWhom] = useState<Whom>('plan');
  const [plan, setPlan] = useState('');
  const [tenantId, setTenantId] = useState('');
  const [country, setCountry] = useState('');
  const [priority, setPriority] = useState('0');
  const [stacks, setStacks] = useState(false);
  const [later, setLater] = useState(false);
  const [day, setDay] = useState('');
  const [endDay, setEndDay] = useState('');
  const [uses, setUses] = useState('');
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  const tomorrow = today(timeZone).add({ days: 1 }).toString();
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const code = currency.trim();
        // An amount is read in its currency, so only once there is a currency code.
        const parsed =
          kind === 'percent'
            ? parsePercent(value, locale)
            : /^[A-Z]{3}$/.test(code)
              ? parseMoney(value, code, locale)
              : undefined;
        const amount = parsed?.ok
          ? 'minor' in parsed
            ? parsed.minor
            : parsed.basisPoints
          : undefined;
        const startsAt = later ? dayStart(day, timeZone) : undefined;
        const endsAt = endDay ? dayStart(endDay, timeZone) : undefined;
        const usesLimit = uses.trim() === '' ? null : Number(uses);
        const missing = missingOf({
          reference: reference.trim(),
          description: description.trim(),
          value: amount,
          currency: code,
          kind,
          whom,
          plan,
          tenantId,
          country: country.trim(),
          starts: startsAt,
          later,
          priority: Number(priority || '0'),
          usesLimit:
            usesLimit === null || (Number.isInteger(usesLimit) && usesLimit > 0)
              ? usesLimit
              : undefined,
          reason: reason.trim(),
        });
        if (missing) {
          setFault(tc(missing));
          return;
        }
        setFault(undefined);
        void run(
          async () => {
            try {
              const made = await apiAsk(
                'post',
                '/api/v1/staff/discounts',
                (body) => typeof body.id === 'string' && typeof body.requestId === 'string',
                {
                  reference: reference.trim(),
                  description: description.trim(),
                  applies,
                  kind,
                  value: amount ?? 0,
                  currency: code || null,
                  priority: Number(priority || '0'),
                  stacks,
                  planReference: plan || null,
                  country: whom === 'country' ? country.trim() : null,
                  tenantId: whom === 'workspace' ? tenantId : null,
                  startsAt: startsAt ?? null,
                  endsAt: endsAt ?? null,
                  usesLimit,
                  reason: reason.trim(),
                },
              );
              return made.id;
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                setFault(discountProblem(refused));
                return false;
              }
              throw refused;
            }
          },
          () => tc('console.discounts.asked', { reference: reference.trim() }),
        ).then((id) => {
          if (id) {
            onDone();
            void navigate(`${consoleBase}/discounts/${id}`);
          }
        });
      }}
    >
      <p>{tc('console.discounts.addLead')}</p>
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <div className="field">
        <label className="field-label" htmlFor="discount-reference">
          {tc('console.discounts.reference')}
        </label>
        <p className="field-description" id="discount-reference-hint">
          {tc('console.discounts.referenceHint')}
        </p>
        <input
          id="discount-reference"
          className="input"
          autoComplete="off"
          spellCheck={false}
          maxLength={40}
          aria-describedby="discount-reference-hint"
          value={reference}
          onChange={(event) => {
            setReference(event.target.value.toUpperCase());
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="discount-description">
          {tc('console.features.description')}
        </label>
        <textarea
          id="discount-description"
          className="input"
          maxLength={500}
          rows={2}
          value={description}
          onChange={(event) => {
            setDescription(event.target.value);
          }}
        />
      </div>
      <Choices
        name="discount-applies"
        label={tc('console.quote.applies')}
        options={(['subscription', 'ticket_fee'] as const).map((one) => ({
          value: one,
          label: appliesName(one),
        }))}
        value={applies}
        onChange={setApplies}
      />
      <Choices
        name="discount-kind"
        label={tc('console.quote.kind')}
        options={(['percent', 'amount'] as const).map((one) => ({
          value: one,
          label: tc(`console.quote.kind.${one}`),
        }))}
        value={kind}
        onChange={setKind}
      />
      <div className="field">
        <label className="field-label" htmlFor="discount-currency">
          {tc('console.subscription.currency')}{' '}
          {kind === 'percent' && <span className="field-optional">{t('forms.optional')}</span>}
        </label>
        <p className="field-description" id="discount-currency-hint">
          {tc(
            kind === 'percent'
              ? 'console.discounts.currencyPercentHint'
              : 'console.discounts.currencyAmountHint',
          )}
        </p>
        <input
          id="discount-currency"
          className="input"
          autoComplete="off"
          spellCheck={false}
          maxLength={3}
          aria-describedby="discount-currency-hint"
          value={currency}
          onChange={(event) => {
            setCurrency(event.target.value.toUpperCase());
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="discount-value">
          {tc(kind === 'percent' ? 'console.quote.valuePercent' : 'console.quote.valueAmount')}
        </label>
        <input
          id="discount-value"
          className="input"
          inputMode="decimal"
          autoComplete="off"
          value={value}
          onChange={(event) => {
            setValue(event.target.value);
          }}
        />
      </div>
      <Choices
        name="discount-whom"
        label={tc('console.discounts.for')}
        options={(['plan', 'workspace', 'country'] as const).map((one) => ({
          value: one,
          label: tc(`console.discounts.whom.${one}`),
        }))}
        value={whom}
        onChange={setWhom}
      />
      {whom === 'workspace' && (
        <WorkspacePicker id="discount-workspace" value={tenantId} onChange={setTenantId} />
      )}
      {whom === 'country' && (
        <div className="field">
          <label className="field-label" htmlFor="discount-country">
            {tc('console.feature.countryCode')}
          </label>
          <p className="field-description" id="discount-country-hint">
            {tc('console.feature.countryCodeHint')} {tc('console.discounts.countryHint')}
          </p>
          <input
            id="discount-country"
            className="input"
            autoComplete="off"
            spellCheck={false}
            maxLength={2}
            aria-describedby="discount-country-hint"
            value={country}
            onChange={(event) => {
              setCountry(event.target.value.toUpperCase());
            }}
          />
        </div>
      )}
      <div className="field">
        <label className="field-label" htmlFor="discount-plan">
          {tc('console.discounts.plan')}{' '}
          {whom !== 'plan' && <span className="field-optional">{t('forms.optional')}</span>}
        </label>
        <select
          id="discount-plan"
          className="select"
          value={plan}
          onChange={(event) => {
            setPlan(event.target.value);
          }}
        >
          <option value="">
            {tc(whom === 'plan' ? 'console.discounts.choosePlan' : 'console.discounts.anyPlan')}
          </option>
          {(plans?.items ?? []).map((one) => (
            <option key={one.id} value={one.reference}>
              {tc('console.plans.rowLabel', { name: one.name, reference: one.reference })}
            </option>
          ))}
        </select>
      </div>
      <div className="field">
        <label className="field-label" htmlFor="discount-priority">
          {tc('console.quote.priority')}
        </label>
        <p className="field-description" id="discount-priority-hint">
          {tc('console.discounts.priorityHint')}
        </p>
        <input
          id="discount-priority"
          className="input"
          inputMode="numeric"
          autoComplete="off"
          aria-describedby="discount-priority-hint"
          value={priority}
          onChange={(event) => {
            setPriority(event.target.value);
          }}
        />
      </div>
      <div className="check-field">
        <input
          id="discount-stacks"
          type="checkbox"
          className="checkbox"
          checked={stacks}
          onChange={(event) => {
            setStacks(event.target.checked);
          }}
        />
        <label htmlFor="discount-stacks">{tc('console.quote.stacks')}</label>
      </div>
      <Choices
        name="discount-when"
        label={tc('console.discounts.starts')}
        options={[false, true].map((one) => ({
          value: String(one),
          label: tc(one ? 'console.feature.fromDay' : 'console.discounts.onApproval'),
        }))}
        value={String(later)}
        onChange={(chosen) => {
          setLater(chosen === 'true');
        }}
      />
      {later && (
        <div className="field">
          <label className="field-label" htmlFor="discount-day">
            {tc('console.feature.day')}
          </label>
          <input
            id="discount-day"
            className="input"
            type="date"
            min={tomorrow}
            value={day}
            onChange={(event) => {
              setDay(event.target.value);
            }}
          />
        </div>
      )}
      <div className="field">
        <label className="field-label" htmlFor="discount-end">
          {tc('console.discounts.endDay')}{' '}
          <span className="field-optional">{t('forms.optional')}</span>
        </label>
        <p className="field-description" id="discount-end-hint">
          {tc('console.discounts.endDayHint')}
        </p>
        <input
          id="discount-end"
          className="input"
          type="date"
          min={tomorrow}
          aria-describedby="discount-end-hint"
          value={endDay}
          onChange={(event) => {
            setEndDay(event.target.value);
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="discount-uses">
          {tc('console.discounts.usesLimit')}{' '}
          <span className="field-optional">{t('forms.optional')}</span>
        </label>
        <p className="field-description" id="discount-uses-hint">
          {tc('console.discounts.usesLimitHint')}
        </p>
        <input
          id="discount-uses"
          className="input"
          inputMode="numeric"
          autoComplete="off"
          aria-describedby="discount-uses-hint"
          value={uses}
          onChange={(event) => {
            setUses(event.target.value);
          }}
        />
      </div>
      <ReasonInput id="discount-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.discounts.submit')}
        </Button>
      </div>
      {identity}
    </form>
  );
}
