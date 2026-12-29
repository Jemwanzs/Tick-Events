import { useState, type ReactNode } from 'react';

import { ApiError, apiAsk } from '../../shared/api/client';
import type { components } from '../../shared/api/schema';
import { formatMoney, parseMoney } from '../../shared/forms/money';
import { parsePercent } from '../../shared/forms/percent';
import { currentLocale, t } from '../../shared/i18n';
import { knownText, tc } from '../../shared/i18n/console';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { InlineAlert } from '../../shared/ui/status';
import { Problem } from '../account/problem';
import { Choices, WorkspacePicker } from './choice-fields';
import { mayReadDiscounts } from './discount-rights';
import type { PlanVersion } from './queries';
import { useConsole } from './use-console';
import { currencyName } from './words';

type QuoteAnswer = components['schemas']['QuoteAnswer'];
type Reduction = QuoteAnswer['subscription'];

/** The rules a quote may use. None is chosen for the person: the rule is open (D-219). */
const ROUNDING = ['half_up', 'half_even', 'down', 'up'] as const;
const MOST_WHAT_IFS = 5;

/** Whom approved discounts are looked up for, besides the plan. */
type Whom = 'plan' | 'workspace' | 'country';

interface WhatIf {
  id: number;
  reference: string;
  applies: 'subscription' | 'ticket_fee';
  kind: 'percent' | 'amount';
  value: string;
  priority: string;
  stacks: boolean;
}

/** A refusal of one field, in words. */
function quoteProblem(field: string, code: string): string {
  return (
    knownText(`console.quote.problems.${field}.${code}`) ??
    knownText(`console.registers.problems.${code}`) ??
    tc('console.change.problems.NOT_VALID')
  );
}

/**
 * Works out what a version's terms come to in one currency, with a rounding rule the
 * person chooses, what-if discounts and, for those who may read them, the approved
 * discounts in force: a preview from the one calculator that charges and keeps nothing
 * (D-323, D-324).
 */
export function QuoteSection({ version }: { version: PlanVersion }): ReactNode {
  const locale = currentLocale();
  const { may } = useConsole();
  const readsDiscounts = mayReadDiscounts(may);
  const [recorded, setRecorded] = useState(false);
  const [whom, setWhom] = useState<Whom>('plan');
  const [tenantId, setTenantId] = useState('');
  const [country, setCountry] = useState('');
  const currencies = version.terms.prices.map(({ currency }) => currency);
  const [currency, setCurrency] = useState(currencies[0] ?? '');
  const [rounding, setRounding] = useState('');
  const [ticket, setTicket] = useState('');
  const [whatIfs, setWhatIfs] = useState<WhatIf[]>([]);
  const [nextId, setNextId] = useState(1);
  const [fault, setFault] = useState<string>();
  const [error, setError] = useState<unknown>();
  const [answer, setAnswer] = useState<QuoteAnswer>();
  const [isBusy, setBusy] = useState(false);
  if (currencies.length === 0) return null;
  const change = (id: number, part: Partial<WhatIf>) => {
    setWhatIfs((all) => all.map((one) => (one.id === id ? { ...one, ...part } : one)));
  };
  return (
    <section className="stack" aria-labelledby="plan-quote">
      <h2 id="plan-quote">{tc('console.quote.title')}</h2>
      <p>{tc('console.quote.lead')}</p>
      <form
        className="form"
        noValidate
        onSubmit={(event) => {
          event.preventDefault();
          setAnswer(undefined);
          setError(undefined);
          if (!rounding) {
            setFault(tc('console.quote.missing.rounding'));
            return;
          }
          if (recorded && whom === 'workspace' && !tenantId) {
            setFault(tc('console.discounts.missing.workspace'));
            return;
          }
          if (recorded && whom === 'country' && !country.trim()) {
            setFault(tc('console.discounts.missing.country'));
            return;
          }
          let ticketPrice: number | null = null;
          if (ticket.trim()) {
            const parsed = parseMoney(ticket, currency, locale);
            if (!parsed.ok) {
              setFault(tc('console.quote.problems.ticketPrice.NOT_VALID'));
              return;
            }
            ticketPrice = parsed.minor;
          }
          const discounts = [];
          for (const one of whatIfs) {
            const parsed =
              one.kind === 'percent'
                ? parsePercent(one.value, locale)
                : parseMoney(one.value, currency, locale);
            const value = parsed.ok ? ('minor' in parsed ? parsed.minor : parsed.basisPoints) : 0;
            const priority = Number(one.priority || '0');
            if (!one.reference.trim() || !parsed.ok || value <= 0 || !Number.isInteger(priority)) {
              setFault(tc('console.quote.missing.discount'));
              return;
            }
            discounts.push({
              reference: one.reference.trim(),
              applies: one.applies,
              kind: one.kind,
              value,
              priority,
              stacks: one.stacks,
            });
          }
          setFault(undefined);
          setBusy(true);
          apiAsk(
            'post',
            ['/api/v1/staff/plans/{id}/versions/{version}/quote', version.planId, version.id],
            (body) => typeof body.subscription === 'object',
            {
              currency,
              rounding,
              ticketPrice,
              discounts,
              ...(recorded && {
                recorded,
                tenantId: whom === 'workspace' ? tenantId : null,
                country: whom === 'country' ? country.trim() : null,
              }),
            },
          )
            .then(setAnswer)
            .catch((refused: unknown) => {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                const [first] = refused.fields;
                setFault(quoteProblem(first?.field ?? '', first?.code ?? ''));
              } else {
                setError(refused);
              }
            })
            .finally(() => {
              setBusy(false);
            });
        }}
      >
        {fault && <InlineAlert tone="error" title={fault} announce />}
        {error !== undefined && <Problem error={error} />}
        <div className="field">
          <label className="field-label" htmlFor="quote-currency">
            {tc('console.subscription.currency')}
          </label>
          <select
            id="quote-currency"
            className="select"
            value={currency}
            onChange={(event) => {
              setCurrency(event.target.value);
              setAnswer(undefined);
            }}
          >
            {currencies.map((code) => (
              <option key={code} value={code}>
                {tc('console.currencies.named', { code, name: currencyName(code) })}
              </option>
            ))}
          </select>
        </div>
        <div className="field">
          <label className="field-label" htmlFor="quote-rounding">
            {tc('console.quote.rounding')}
          </label>
          <p className="field-description" id="quote-rounding-hint">
            {tc('console.quote.roundingHint')}
          </p>
          <select
            id="quote-rounding"
            className="select"
            aria-describedby="quote-rounding-hint"
            value={rounding}
            onChange={(event) => {
              setRounding(event.target.value);
            }}
          >
            <option value="">{tc('console.quote.chooseRounding')}</option>
            {ROUNDING.map((rule) => (
              <option key={rule} value={rule}>
                {tc(`console.quote.rule.${rule}`)}
              </option>
            ))}
          </select>
        </div>
        <div className="field">
          <label className="field-label" htmlFor="quote-ticket">
            {tc('console.quote.ticketPrice')}{' '}
            <span className="field-optional">{t('forms.optional')}</span>
          </label>
          <p className="field-description" id="quote-ticket-hint">
            {tc('console.quote.ticketPriceHint')}
          </p>
          <input
            id="quote-ticket"
            className="input"
            inputMode="decimal"
            autoComplete="off"
            aria-describedby="quote-ticket-hint"
            value={ticket}
            onChange={(event) => {
              setTicket(event.target.value);
            }}
          />
        </div>
        {readsDiscounts && (
          <fieldset className="field fieldset">
            <legend className="field-label">{tc('console.quote.recordedTitle')}</legend>
            <div className="check-field">
              <input
                id="quote-recorded"
                type="checkbox"
                className="checkbox"
                aria-describedby="quote-recorded-hint"
                checked={recorded}
                onChange={(event) => {
                  setRecorded(event.target.checked);
                  // The answer shown is always the one asked with this choice.
                  setAnswer(undefined);
                }}
              />
              <label htmlFor="quote-recorded">{tc('console.quote.recorded')}</label>
            </div>
            <p className="field-description" id="quote-recorded-hint">
              {tc('console.quote.recordedHint')}
            </p>
            {recorded && (
              <>
                <Choices
                  name="quote-whom"
                  label={tc('console.quote.whom')}
                  options={(['plan', 'workspace', 'country'] as const).map((one) => ({
                    value: one,
                    label: tc(`console.quote.whom.${one}`),
                  }))}
                  value={whom}
                  onChange={setWhom}
                />
                {whom === 'workspace' && (
                  <WorkspacePicker id="quote-workspace" value={tenantId} onChange={setTenantId} />
                )}
                {whom === 'country' && (
                  <div className="field">
                    <label className="field-label" htmlFor="quote-country">
                      {tc('console.feature.countryCode')}
                    </label>
                    <p className="field-description" id="quote-country-hint">
                      {tc('console.feature.countryCodeHint')}
                    </p>
                    <input
                      id="quote-country"
                      className="input"
                      autoComplete="off"
                      spellCheck={false}
                      maxLength={2}
                      aria-describedby="quote-country-hint"
                      value={country}
                      onChange={(event) => {
                        setCountry(event.target.value.toUpperCase());
                      }}
                    />
                  </div>
                )}
              </>
            )}
          </fieldset>
        )}
        <fieldset className="field fieldset">
          <legend className="field-label">{tc('console.quote.whatIfs')}</legend>
          <p className="field-description">{tc('console.quote.whatIfsHint')}</p>
          {whatIfs.map((one, index) => {
            const own = (part: string) => `quote-${String(one.id)}-${part}`;
            const label = tc('console.quote.whatIfNumber', { number: index + 1 });
            return (
              <fieldset key={one.id} className="fieldset choice-group stack">
                <legend className="field-sublabel">{label}</legend>
                <div className="field">
                  <label className="field-label" htmlFor={own('reference')}>
                    {tc('console.quote.reference')}
                  </label>
                  <input
                    id={own('reference')}
                    className="input"
                    autoComplete="off"
                    maxLength={40}
                    value={one.reference}
                    onChange={(event) => {
                      change(one.id, { reference: event.target.value });
                    }}
                  />
                </div>
                <div className="field">
                  <label className="field-label" htmlFor={own('applies')}>
                    {tc('console.quote.applies')}
                  </label>
                  <select
                    id={own('applies')}
                    className="select"
                    value={one.applies}
                    onChange={(event) => {
                      change(one.id, { applies: event.target.value as WhatIf['applies'] });
                    }}
                  >
                    <option value="subscription">{tc('console.quote.applies.subscription')}</option>
                    <option value="ticket_fee">{tc('console.quote.applies.ticket_fee')}</option>
                  </select>
                </div>
                <div className="field">
                  <label className="field-label" htmlFor={own('kind')}>
                    {tc('console.quote.kind')}
                  </label>
                  <select
                    id={own('kind')}
                    className="select"
                    value={one.kind}
                    onChange={(event) => {
                      change(one.id, { kind: event.target.value as WhatIf['kind'] });
                    }}
                  >
                    <option value="percent">{tc('console.quote.kind.percent')}</option>
                    <option value="amount">{tc('console.quote.kind.amount')}</option>
                  </select>
                </div>
                <div className="field">
                  <label className="field-label" htmlFor={own('value')}>
                    {tc(
                      one.kind === 'percent'
                        ? 'console.quote.valuePercent'
                        : 'console.quote.valueAmount',
                    )}
                  </label>
                  <input
                    id={own('value')}
                    className="input"
                    inputMode="decimal"
                    autoComplete="off"
                    value={one.value}
                    onChange={(event) => {
                      change(one.id, { value: event.target.value });
                    }}
                  />
                </div>
                <div className="field">
                  <label className="field-label" htmlFor={own('priority')}>
                    {tc('console.quote.priority')}
                  </label>
                  <p className="field-description" id={own('priority-hint')}>
                    {tc('console.quote.priorityHint')}
                  </p>
                  <input
                    id={own('priority')}
                    className="input"
                    inputMode="numeric"
                    autoComplete="off"
                    aria-describedby={own('priority-hint')}
                    value={one.priority}
                    onChange={(event) => {
                      change(one.id, { priority: event.target.value });
                    }}
                  />
                </div>
                <div className="check-field">
                  <input
                    id={own('stacks')}
                    type="checkbox"
                    className="checkbox"
                    checked={one.stacks}
                    onChange={(event) => {
                      change(one.id, { stacks: event.target.checked });
                    }}
                  />
                  <label htmlFor={own('stacks')}>{tc('console.quote.stacks')}</label>
                </div>
                <div>
                  <Button
                    variant="quiet"
                    onClick={() => {
                      setWhatIfs((all) => all.filter(({ id }) => id !== one.id));
                    }}
                  >
                    {tc('console.quote.removeWhatIf', { number: index + 1 })}
                  </Button>
                </div>
              </fieldset>
            );
          })}
          {whatIfs.length < MOST_WHAT_IFS && (
            <div>
              <Button
                variant="secondary"
                onClick={() => {
                  setWhatIfs((all) => [
                    ...all,
                    {
                      id: nextId,
                      reference: '',
                      applies: 'subscription',
                      kind: 'percent',
                      value: '',
                      priority: '0',
                      stacks: false,
                    },
                  ]);
                  setNextId(nextId + 1);
                }}
              >
                {tc('console.quote.addWhatIf')}
              </Button>
            </div>
          )}
        </fieldset>
        <div>
          <Button type="submit" isPending={isBusy} pendingLabel={tc('console.quote.working')}>
            {tc('console.quote.submit')}
          </Button>
        </div>
      </form>
      {answer && <Answer answer={answer} recorded={recorded} />}
    </section>
  );
}

function Answer({ answer, recorded }: { answer: QuoteAnswer; recorded: boolean }): ReactNode {
  const locale = currentLocale();
  const money = (minor: number) => formatMoney(minor, answer.currency, locale);
  const lines = (reduction: Reduction) => [
    ...reduction.lines.map(({ reference, amount }) => ({
      label: tc('console.quote.discountLine', { reference }),
      value: `−${money(amount)}`,
    })),
    ...(reduction.leftOut.length > 0
      ? [{ label: tc('console.quote.leftOut'), value: reduction.leftOut.join(', ') }]
      : []),
  ];
  const { subscription, ticket } = answer;
  return (
    <div className="stack" role="status">
      <h3>
        {tc('console.quote.answerTitle', {
          rule: knownText(`console.quote.rule.${answer.rounding}`) ?? answer.rounding,
        })}
      </h3>
      <InlineAlert tone="info" title={tc('console.quote.previewOnly')} />
      {recorded && (
        <p>
          {answer.recorded.length > 0
            ? tc('console.quote.recordedUsed', { references: answer.recorded.join(', ') })
            : tc('console.quote.recordedNone')}
        </p>
      )}
      <section className="stack" aria-labelledby="quote-subscription">
        <h4 id="quote-subscription">{tc('console.quote.subscription')}</h4>
        <DescriptionList
          items={[
            { label: tc('console.plan.baseAmount'), value: money(subscription.start) },
            ...lines(subscription),
            { label: tc('console.quote.total'), value: money(subscription.total) },
          ]}
        />
      </section>
      {ticket && (
        <section className="stack" aria-labelledby="quote-ticket-fee">
          <h4 id="quote-ticket-fee">{tc('console.quote.ticketFee')}</h4>
          <DescriptionList
            items={[
              { label: tc('console.quote.ticketPrice'), value: money(ticket.price) },
              { label: tc('console.quote.percentagePart'), value: money(ticket.percentagePart) },
              { label: tc('console.plan.ticketFee'), value: money(ticket.fixedPart) },
              ...lines(ticket.fee),
              { label: tc('console.quote.fee'), value: money(ticket.fee.total) },
            ]}
          />
          <p>{tc('console.quote.ticketNote')}</p>
        </section>
      )}
    </div>
  );
}
