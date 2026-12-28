import { useState, type ReactNode } from 'react';
import { useNavigate } from 'react-router';

import { ApiError, apiSend } from '../../shared/api/client';
import { formatMoneyInput, parseMoney, type MoneyProblem } from '../../shared/forms/money';
import { formatPercentInput, parsePercent } from '../../shared/forms/percent';
import { currentLocale, t } from '../../shared/i18n';
import { tc } from '../../shared/i18n/console';
import { Button } from '../../shared/ui/button';
import { TextLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { ConsolePage, NotAllowed } from './console-page';
import { codesIn } from './integrations-page';
import { entitlementName, useVersion, versionPath } from './plan-version-page';
import { billingName, NothingChargedYet, planProblem, PLANS_CREATE } from './plans-page';
import type { PlanTerms, PlanVersion } from './queries';
import { useChange } from './use-change';
import { useConsole } from './use-console';

/** The API's own limits. */
const LONGEST_DESCRIPTION = 1000;
const LONGEST_NOTE = 1000;

interface PriceRow {
  key: number;
  currency: string;
  base: string;
  fee: string;
  ticketFee: string;
}

interface Allowance {
  included: boolean;
  quantity: string;
}

/** Changes a draft's terms, all at once. Only a draft changes, and nobody is offered it. */
export function PlanDraftPage(): ReactNode {
  const { may } = useConsole();
  const title = tc('console.plan.editDraft');
  const { version, page } = useVersion(title);
  if (!version) return page;
  const back = (
    <p>
      <TextLink to={versionPath(version.planId, version.id)}>
        {tc('console.plan.backToVersion', { number: version.number })}
      </TextLink>
    </p>
  );
  if (!may(PLANS_CREATE)) {
    return (
      <ConsolePage title={title}>
        {back}
        <NotAllowed />
      </ConsolePage>
    );
  }
  return (
    <ConsolePage
      title={title}
      lead={tc('console.plan.editLead', { name: version.terms.name, number: version.number })}
    >
      {back}
      <NothingChargedYet />
      {version.state !== 'draft' ? (
        <InlineAlert tone="info" title={tc('console.plans.problems.state.NOT_DRAFT')} />
      ) : version.requestId ? (
        <InlineAlert tone="info" title={tc('console.plan.requestOpen')}>
          {tc('console.plan.requestOpenHint')}
        </InlineAlert>
      ) : (
        <DraftForm key={version.revision} version={version} />
      )}
    </ConsolePage>
  );
}

function moneyProblem(problem: MoneyProblem): string {
  return tc(`console.plan.problems.money.${problem}`);
}

function DraftForm({ version }: { version: PlanVersion }): ReactNode {
  const navigate = useNavigate();
  const locale = currentLocale();
  const { run, isBusy, problem, identity } = useChange();
  const { terms, catalogue } = version;
  const [name, setName] = useState(terms.name);
  const [description, setDescription] = useState(terms.description ?? '');
  const [billing, setBilling] = useState(terms.billing);
  const [trialDays, setTrialDays] = useState(String(terms.trialDays));
  const [graceDays, setGraceDays] = useState(String(terms.graceDays));
  const [markets, setMarkets] = useState(terms.markets.join(', '));
  const [note, setNote] = useState(terms.note ?? '');
  const [prices, setPrices] = useState<PriceRow[]>(() =>
    terms.prices.map((price, key) => ({
      key,
      currency: price.currency,
      base: formatMoneyInput(price.baseAmount, price.currency, locale),
      fee: formatPercentInput(price.feeBasisPoints, locale),
      ticketFee: formatMoneyInput(price.ticketFeeAmount, price.currency, locale),
    })),
  );
  const [nextKey, setNextKey] = useState(terms.prices.length);
  const [allowances, setAllowances] = useState<Record<string, Allowance>>(() =>
    Object.fromEntries(
      catalogue.entitlements.map(({ key }) => {
        const given = terms.entitlements.find((one) => one.key === key);
        return [
          key,
          {
            included: given?.included ?? false,
            quantity:
              given?.quantity === null || given?.quantity === undefined
                ? ''
                : String(given.quantity),
          },
        ];
      }),
    ),
  );
  const [reason, setReason] = useState('');
  const [faults, setFaults] = useState<string[]>([]);
  const changePrice = (key: number, part: Partial<PriceRow>) => {
    setPrices((all) => all.map((one) => (one.key === key ? { ...one, ...part } : one)));
  };
  const contract = billing === 'contract';

  /** The terms as the API takes them, or what stops them being read. */
  const read = (): { terms: PlanTerms } | { faults: string[] } => {
    const found: string[] = [];
    const days = (text: string, largest: number, what: string): number => {
      const value = /^\d{1,3}$/.test(text.trim()) ? Number.parseInt(text.trim(), 10) : NaN;
      if (Number.isNaN(value) || value > largest) {
        found.push(tc('console.plan.problems.days', { field: what, largest }));
        return 0;
      }
      return value;
    };
    if (!name.trim()) found.push(tc('console.plans.problems.name.REQUIRED'));
    const read: PlanTerms = {
      name: name.trim(),
      description: description.trim() || null,
      billing,
      trialDays: days(trialDays, 365, tc('console.plan.trialDays')),
      graceDays: days(graceDays, 90, tc('console.plan.graceDays')),
      markets: codesIn(markets),
      note: note.trim() || null,
      prices: contract
        ? []
        : prices.map((row) => {
            const currency = row.currency.trim().toUpperCase();
            if (!/^[A-Z]{3}$/.test(currency)) {
              found.push(tc('console.plan.problems.currency'));
              return { currency, baseAmount: 0, feeBasisPoints: 0, ticketFeeAmount: 0 };
            }
            const money = (text: string, what: string): number => {
              const parsed = parseMoney(text.trim() || '0', currency, locale);
              if (parsed.ok) return parsed.minor;
              found.push(`${currency} · ${what}: ${moneyProblem(parsed.problem)}`);
              return 0;
            };
            const rate = parsePercent(row.fee.trim() || '0', locale);
            if (!rate.ok) {
              found.push(
                `${currency} · ${tc('console.plan.feeRate')}: ${tc(`console.plan.problems.rate.${rate.problem}`)}`,
              );
            }
            return {
              currency,
              baseAmount: money(row.base, tc('console.plan.baseAmount')),
              feeBasisPoints: rate.ok ? rate.basisPoints : 0,
              ticketFeeAmount: money(row.ticketFee, tc('console.plan.ticketFee')),
            };
          }),
      entitlements: catalogue.entitlements.flatMap(({ key, kind }): PlanTerms['entitlements'] => {
        const one = allowances[key];
        if (!one?.included) return [];
        if (kind !== 'limit' || one.quantity.trim() === '') {
          return [{ key, included: true, quantity: null }];
        }
        if (!/^\d{1,9}$/.test(one.quantity.trim())) {
          found.push(tc('console.plan.problems.quantity', { name: entitlementName(key) }));
          return [];
        }
        return [{ key, included: true, quantity: Number.parseInt(one.quantity.trim(), 10) }];
      }),
    };
    return found.length > 0 ? { faults: found } : { terms: read };
  };

  return (
    <form
      className="form measure"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const result = read();
        if ('faults' in result) {
          setFaults(result.faults);
          return;
        }
        setFaults([]);
        void run(
          async () => {
            try {
              await apiSend(
                'put',
                ['/api/v1/staff/plans/{id}/versions/{version}', version.planId, version.id],
                {
                  revision: version.revision,
                  terms: result.terms,
                  reason: reason.trim() || null,
                },
              );
              return true;
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                setFaults([
                  ...new Set(refused.fields.map(({ field, code }) => planProblem(field, code))),
                ]);
                return false;
              }
              throw refused;
            }
          },
          () => tc('console.plan.draftSaved', { number: version.number }),
        ).then((saved) => {
          if (saved) void navigate(versionPath(version.planId, version.id));
        });
      }}
    >
      {problem}
      {faults.length > 0 && (
        <InlineAlert tone="error" title={tc('console.plan.problems.title')} announce>
          <ul>
            {faults.map((fault) => (
              <li key={fault}>{fault}</li>
            ))}
          </ul>
        </InlineAlert>
      )}
      <div className="field">
        <label className="field-label" htmlFor="draft-name">
          {tc('console.plans.name')}
        </label>
        <input
          id="draft-name"
          className="input"
          autoComplete="off"
          maxLength={80}
          value={name}
          onChange={(event) => {
            setName(event.target.value);
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="draft-description">
          {tc('console.plan.description')}
          <span className="field-optional"> {t('forms.optional')}</span>
        </label>
        <textarea
          id="draft-description"
          className="input"
          rows={3}
          maxLength={LONGEST_DESCRIPTION}
          value={description}
          onChange={(event) => {
            setDescription(event.target.value);
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="draft-billing">
          {tc('console.plans.billing')}
        </label>
        <p className="field-description" id="draft-billing-hint">
          {tc('console.plan.billingHint')}
        </p>
        <select
          id="draft-billing"
          className="select"
          aria-describedby="draft-billing-hint"
          value={billing}
          onChange={(event) => {
            setBilling(event.target.value);
          }}
        >
          {catalogue.billing.map((one) => (
            <option key={one} value={one}>
              {billingName(one)}
            </option>
          ))}
        </select>
      </div>
      <ShortInput
        id="draft-trial"
        label={tc('console.plan.trialDays')}
        hint={tc('console.plan.trialDaysHint')}
        value={trialDays}
        inputMode="numeric"
        onChange={setTrialDays}
      />
      <ShortInput
        id="draft-grace"
        label={tc('console.plan.graceDays')}
        hint={tc('console.plan.graceDaysHint')}
        value={graceDays}
        inputMode="numeric"
        onChange={setGraceDays}
      />
      <div className="field">
        <label className="field-label" htmlFor="draft-markets">
          {tc('console.plan.markets')}
        </label>
        <p className="field-description" id="draft-markets-hint">
          {tc('console.plan.marketsHint')}
        </p>
        <input
          id="draft-markets"
          className="input"
          autoComplete="off"
          spellCheck={false}
          aria-describedby="draft-markets-hint"
          value={markets}
          onChange={(event) => {
            setMarkets(event.target.value);
          }}
        />
      </div>
      <fieldset className="field fieldset" aria-describedby="draft-prices-hint">
        <legend className="field-label">{tc('console.plan.prices')}</legend>
        <p className="field-description" id="draft-prices-hint">
          {tc(contract ? 'console.plan.contractPrices' : 'console.plan.pricesHint')}
        </p>
        {!contract &&
          prices.map((row, index) => (
            <fieldset className="field fieldset" key={row.key}>
              <legend className="field-label">
                {tc('console.plan.priceNumber', { number: index + 1 })}
              </legend>
              <ShortInput
                id={`price-${String(row.key)}-currency`}
                label={tc('console.plan.currency')}
                hint={tc('console.plan.currencyHint')}
                value={row.currency}
                maxLength={3}
                onChange={(currency) => {
                  changePrice(row.key, { currency: currency.toUpperCase() });
                }}
              />
              <ShortInput
                id={`price-${String(row.key)}-base`}
                label={tc('console.plan.baseAmount')}
                hint={tc('console.plan.baseAmountHint')}
                value={row.base}
                inputMode="decimal"
                onChange={(base) => {
                  changePrice(row.key, { base });
                }}
              />
              <ShortInput
                id={`price-${String(row.key)}-fee`}
                label={tc('console.plan.feeRate')}
                hint={tc('console.plan.feeRateHint')}
                value={row.fee}
                inputMode="decimal"
                onChange={(fee) => {
                  changePrice(row.key, { fee });
                }}
              />
              <ShortInput
                id={`price-${String(row.key)}-ticket`}
                label={tc('console.plan.ticketFee')}
                hint={tc('console.plan.ticketFeeHint')}
                value={row.ticketFee}
                inputMode="decimal"
                onChange={(ticketFee) => {
                  changePrice(row.key, { ticketFee });
                }}
              />
              <div>
                <Button
                  variant="quiet"
                  onClick={() => {
                    setPrices((all) => all.filter((one) => one.key !== row.key));
                  }}
                >
                  {tc('console.plan.removePrice', { number: index + 1 })}
                </Button>
              </div>
            </fieldset>
          ))}
        {!contract && (
          <div>
            <Button
              variant="secondary"
              onClick={() => {
                setPrices((all) => [
                  ...all,
                  { key: nextKey, currency: '', base: '', fee: '', ticketFee: '' },
                ]);
                setNextKey(nextKey + 1);
              }}
            >
              {tc('console.plan.addPrice')}
            </Button>
          </div>
        )}
      </fieldset>
      <fieldset className="field fieldset" aria-describedby="draft-entitlements-hint">
        <legend className="field-label">{tc('console.plan.entitlements')}</legend>
        <p className="field-description" id="draft-entitlements-hint">
          {tc('console.plan.entitlementsHint')}
        </p>
        {catalogue.entitlements.map(({ key, kind }) => {
          const one = allowances[key] ?? { included: false, quantity: '' };
          const set = (part: Partial<Allowance>) => {
            setAllowances((all) => ({ ...all, [key]: { ...one, ...part } }));
          };
          return (
            <div className="stack" key={key}>
              <div className="check-field">
                <input
                  id={`entitlement-${key}-included`}
                  type="checkbox"
                  className="checkbox"
                  checked={one.included}
                  onChange={(event) => {
                    set({ included: event.target.checked });
                  }}
                />
                <label htmlFor={`entitlement-${key}-included`}>{entitlementName(key)}</label>
              </div>
              {kind === 'limit' && one.included && (
                <ShortInput
                  id={`entitlement-${key}`}
                  label={tc('console.plan.quantity', { name: entitlementName(key) })}
                  hint={tc('console.plan.quantityHint')}
                  value={one.quantity}
                  inputMode="numeric"
                  onChange={(quantity) => {
                    set({ quantity });
                  }}
                />
              )}
            </div>
          );
        })}
      </fieldset>
      <div className="field">
        <label className="field-label" htmlFor="draft-note">
          {tc('console.plan.note')}
          <span className="field-optional"> {t('forms.optional')}</span>
        </label>
        <p className="field-description" id="draft-note-hint">
          {tc('console.plan.noteHint')}
        </p>
        <textarea
          id="draft-note"
          className="input"
          rows={3}
          maxLength={LONGEST_NOTE}
          aria-describedby="draft-note-hint"
          value={note}
          onChange={(event) => {
            setNote(event.target.value);
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="draft-reason">
          {tc('console.change.reason')}
          <span className="field-optional"> {t('forms.optional')}</span>
        </label>
        <p className="field-description" id="draft-reason-hint">
          {tc('console.plan.draftReasonHint')}
        </p>
        <input
          id="draft-reason"
          className="input"
          autoComplete="off"
          maxLength={1000}
          aria-describedby="draft-reason-hint"
          value={reason}
          onChange={(event) => {
            setReason(event.target.value);
          }}
        />
      </div>
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.plan.saveDraft')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

/** A labelled text input with a hint, for the short fields of the terms. */
function ShortInput({
  id,
  label,
  hint,
  value,
  inputMode,
  maxLength,
  onChange,
}: {
  id: string;
  label: string;
  hint: string;
  value: string;
  inputMode?: 'decimal' | 'numeric';
  maxLength?: number;
  onChange: (value: string) => void;
}): ReactNode {
  return (
    <div className="field">
      <label className="field-label" htmlFor={id}>
        {label}
      </label>
      <p className="field-description" id={`${id}-hint`}>
        {hint}
      </p>
      <input
        id={id}
        className="input"
        autoComplete="off"
        spellCheck={false}
        inputMode={inputMode}
        maxLength={maxLength}
        aria-describedby={`${id}-hint`}
        value={value}
        onChange={(event) => {
          onChange(event.target.value);
        }}
      />
    </div>
  );
}
