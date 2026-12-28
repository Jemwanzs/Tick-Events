import { useQuery, useQueryClient } from '@tanstack/react-query';
import { getCountryCallingCode } from 'libphonenumber-js/min';
import { useEffect, useId, useMemo, useState, type ReactNode } from 'react';
import { useFormContext, useWatch, type FieldPath, type UseFormReturn } from 'react-hook-form';
import { useNavigate, useParams } from 'react-router';
import * as v from 'valibot';

import { ApiError, apiAsk, apiSend } from '../../shared/api/client';
import { countries } from '../../shared/forms/countries';
import { timeZones } from '../../shared/forms/event-time';
import { CheckboxGroupField, SelectField, TextField } from '../../shared/forms/fields';
import { Form, useFieldId, useSchemaForm } from '../../shared/forms/form';
import { isPhoneCountry } from '../../shared/forms/phone';
import { currentLocale } from '../../shared/i18n';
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
import { countryName, MARKETS_PERMISSION } from './markets-page';
import {
  consoleKey,
  currenciesQuery,
  languagesQuery,
  marketQuery,
  marketsQuery,
  type MarketProfile,
  type MarketSettings,
} from './queries';
import { ConsoleRefusal, ConsoleUnread } from './refusal';
import { useConsole } from './use-console';
import { currencyName, languageName } from './words';

/** The API's own limits. */
const LONGEST_NOTE = 1000;
const LONGEST_REASON = 1000;

interface Values {
  country: string;
  currencies: string[];
  defaultCurrency: string;
  languages: string[];
  defaultLanguage: string;
  timezones: string[];
  defaultTimezone: string;
  callingCode: string;
  note: string;
  reason: string;
}

const FIELDS: readonly (keyof Values)[] = [
  'country',
  'currencies',
  'defaultCurrency',
  'languages',
  'defaultLanguage',
  'timezones',
  'defaultTimezone',
  'callingCode',
  'note',
  'reason',
];

function problem(code: string): string {
  return (
    knownText(`console.marketForm.problems.${code}`) ?? tc('console.change.problems.NOT_VALID')
  );
}

const listed = (code: string) =>
  v.pipe(v.array(v.string()), v.minLength(1, problem(code)), v.maxLength(50, problem('TOO_MANY')));
const chosen = v.pipe(v.string(), v.trim(), v.minLength(1, problem('REQUIRED')));

/** The settings the API checks again, with defaults that must be among the chosen. */
function schema(isNew: boolean) {
  return v.pipe(
    v.object({
      country: isNew ? chosen : v.string(),
      currencies: listed('currencies'),
      defaultCurrency: chosen,
      languages: listed('languages'),
      defaultLanguage: chosen,
      timezones: listed('timezones'),
      defaultTimezone: chosen,
      callingCode: v.pipe(
        v.string(),
        v.trim(),
        v.minLength(1, problem('REQUIRED')),
        v.regex(/^\+[1-9][0-9]{0,3}$/, problem('callingCode')),
      ),
      note: v.pipe(v.string(), v.trim(), v.maxLength(LONGEST_NOTE, problem('TOO_LONG'))),
      reason: v.pipe(
        v.string(),
        v.trim(),
        v.minLength(1, tc('console.change.problems.reason')),
        v.maxLength(LONGEST_REASON, problem('TOO_LONG')),
      ),
    }),
    v.forward(
      v.check(
        ({ currencies, defaultCurrency }) => currencies.includes(defaultCurrency),
        problem('NOT_LISTED'),
      ),
      ['defaultCurrency'],
    ),
    v.forward(
      v.check(
        ({ languages, defaultLanguage }) => languages.includes(defaultLanguage),
        problem('NOT_LISTED'),
      ),
      ['defaultLanguage'],
    ),
    v.forward(
      v.check(
        ({ timezones, defaultTimezone }) => timezones.includes(defaultTimezone),
        problem('NOT_LISTED'),
      ),
      ['defaultTimezone'],
    ),
  );
}

function settingsOf(values: Values): MarketSettings {
  return {
    currencies: values.currencies,
    defaultCurrency: values.defaultCurrency,
    languages: values.languages,
    defaultLanguage: values.defaultLanguage,
    timezones: values.timezones,
    defaultTimezone: values.defaultTimezone,
    callingCode: values.callingCode,
    ...(values.note ? { note: values.note } : {}),
  };
}

/** Puts what the API refused next to the fields. False if the error is about more. */
function showProblems(form: UseFormReturn<Values, unknown, Values>, error: unknown): boolean {
  if (!(error instanceof ApiError) || error.fields.length === 0) return false;
  if (!error.fields.every(({ field }) => (FIELDS as readonly string[]).includes(field)))
    return false;
  for (const { field, code } of error.fields) {
    form.setError(field as FieldPath<Values>, { type: 'server', message: problem(code) });
  }
  return true;
}

/** Prepares a country as a market: planned, with nothing switched on (D-294). */
export function CreateMarketPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.marketForm.create')} lead={tc('console.marketForm.createLead')}>
      <p>
        <TextLink to={`${consoleBase}/markets`}>{tc('console.markets.back')}</TextLink>
      </p>
      {may(MARKETS_PERMISSION) ? <Registers /> : <NotAllowed />}
    </ConsolePage>
  );
}

/** Changes a market's currencies, languages, time zones, calling code and note. */
export function ChangeMarketPage(): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(MARKETS_PERMISSION);
  const { data, error, refetch } = useQuery({ ...marketQuery(person, id), enabled: allowed });
  const title = tc('console.marketForm.change');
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
    <ConsolePage title={title} lead={tc('console.marketForm.changeLead', { name })}>
      <p>
        <TextLink to={`${consoleBase}/markets/${data.market.id}`}>
          {tc('console.change.back', { name })}
        </TextLink>
      </p>
      <Registers key={data.market.version} profile={data} />
    </ConsolePage>
  );
}

/** Reads what may be offered before showing the form. */
function Registers({ profile }: { profile?: MarketProfile }): ReactNode {
  const { person } = useConsole();
  const currencies = useQuery(currenciesQuery(person));
  const languages = useQuery(languagesQuery(person));
  const markets = useQuery({ ...marketsQuery(person), enabled: !profile });
  const failed = currencies.error ?? languages.error ?? markets.error;
  if (!currencies.data || !languages.data || (!profile && !markets.data)) {
    return (
      <ConsoleUnread
        error={failed}
        onRetry={() => {
          void currencies.refetch();
          void languages.refetch();
          void markets.refetch();
        }}
      />
    );
  }
  const offeredCurrencies = currencies.data.items
    .filter(
      ({ status, code }) =>
        status === 'enabled' || profile?.market.settings.currencies.includes(code),
    )
    .map(({ code }) => code);
  const offeredLanguages = languages.data.items
    .filter(
      ({ status, tag }) => status === 'enabled' || profile?.market.settings.languages.includes(tag),
    )
    .map(({ tag }) => tag);
  if (offeredCurrencies.length === 0 || offeredLanguages.length === 0) {
    return (
      <InlineAlert tone="info" title={tc('console.marketForm.registersEmpty')}>
        <span className="cluster">
          <TextLink to={`${consoleBase}/currencies`}>{tc('console.menu.currencies')}</TextLink>
          <TextLink to={`${consoleBase}/languages`}>{tc('console.menu.languages')}</TextLink>
        </span>
      </InlineAlert>
    );
  }
  const taken = new Set((markets.data?.items ?? []).map(({ country }) => country));
  return (
    <MarketForm
      profile={profile}
      currencies={offeredCurrencies}
      languages={offeredLanguages}
      taken={taken}
    />
  );
}

function MarketForm({
  profile,
  currencies,
  languages,
  taken,
}: {
  profile: MarketProfile | undefined;
  currencies: readonly string[];
  languages: readonly string[];
  taken: ReadonlySet<string>;
}): ReactNode {
  const { person } = useConsole();
  const client = useQueryClient();
  const navigate = useNavigate();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const [unchanged, setUnchanged] = useState(false);
  const isNew = profile === undefined;
  const settings = profile?.market.settings;
  const form = useSchemaForm(schema(isNew), {
    country: '',
    currencies: settings?.currencies ?? [],
    defaultCurrency: settings?.defaultCurrency ?? '',
    languages: settings?.languages ?? [],
    defaultLanguage: settings?.defaultLanguage ?? '',
    timezones: settings?.timezones ?? [],
    defaultTimezone: settings?.defaultTimezone ?? '',
    callingCode: settings?.callingCode ?? '',
    note: settings?.note ?? '',
    reason: '',
  });
  const locale = currentLocale();
  const countryOptions = useMemo(
    () =>
      countries(locale)
        .filter(({ code }) => !taken.has(code))
        .map(({ code, name }) => ({ value: code, label: `${name} (${code})` })),
    [locale, taken],
  );
  return (
    <div className="measure stack">
      <Form
        form={form}
        onValid={(values) =>
          attempt(async () => {
            setUnchanged(false);
            let id = profile?.market.id;
            try {
              if (profile) {
                await confirmed(() =>
                  apiSend('put', ['/api/v1/staff/markets/{id}', profile.market.id], {
                    settings: settingsOf(values),
                    version: profile.market.version,
                    reason: values.reason,
                  }),
                );
              } else {
                const made = await confirmed(() =>
                  apiAsk('post', '/api/v1/staff/markets', (body) => typeof body.id === 'string', {
                    country: values.country,
                    settings: settingsOf(values),
                    reason: values.reason,
                  }),
                );
                id = made.id;
              }
            } catch (refused) {
              if (
                refused instanceof ApiError &&
                refused.fields.some(({ field }) => field === 'details')
              ) {
                setUnchanged(true);
                return;
              }
              if (showProblems(form, refused)) return;
              throw refused;
            }
            void client.invalidateQueries({ queryKey: consoleKey(person) });
            const name = countryName(profile?.market.country ?? values.country);
            showToast(
              tc(isNew ? 'console.marketForm.created' : 'console.marketForm.changed', { name }),
              'success',
            );
            await navigate(`${consoleBase}/markets/${id ?? ''}`);
          })
        }
      >
        {isNew && (
          <>
            <SelectField
              name="country"
              label={tc('console.markets.country')}
              description={tc('console.marketForm.countryHint')}
              options={countryOptions}
              placeholder={tc('console.marketForm.choose')}
            />
            <CallingCodeFromCountry />
          </>
        )}
        <ListWithDefault
          list="currencies"
          fallback="defaultCurrency"
          label={tc('console.marketForm.currencies')}
          description={tc('console.marketForm.currenciesHint')}
          defaultLabel={tc('console.market.defaultCurrency')}
          options={currencies.map((code) => ({
            value: code,
            label: `${code} · ${currencyName(code)}`,
          }))}
        />
        <ListWithDefault
          list="languages"
          fallback="defaultLanguage"
          label={tc('console.marketForm.languages')}
          description={tc('console.marketForm.languagesHint')}
          defaultLabel={tc('console.market.defaultLanguage')}
          options={languages.map((tag) => ({ value: tag, label: `${languageName(tag)} (${tag})` }))}
        />
        <TimeZonesField />
        <TextField
          name="callingCode"
          label={tc('console.market.callingCode')}
          description={tc('console.marketForm.callingCodeHint')}
          inputMode="tel"
          autoComplete="off"
        />
        <TextField
          name="note"
          label={tc('console.market.note')}
          description={tc('console.marketForm.noteHint')}
          isOptional
          autoComplete="off"
        />
        <TextField
          name="reason"
          label={tc('console.change.reason')}
          description={tc('console.markets.reasonHint')}
          autoComplete="off"
        />
        {unchanged && (
          <InlineAlert tone="warning" title={tc('console.marketForm.unchanged')} announce>
            {tc('console.marketForm.unchangedHint')}
          </InlineAlert>
        )}
        {error !== undefined && <ConsoleRefusal error={error} />}
        <div>
          <Button
            type="submit"
            isPending={form.formState.isSubmitting}
            pendingLabel={tc('console.change.saving')}
          >
            {tc(isNew ? 'console.marketForm.createSubmit' : 'console.marketForm.changeSubmit')}
          </Button>
        </div>
      </Form>
      {dialog}
    </div>
  );
}

/** Fills in the calling code of the chosen country, until someone types their own. */
function CallingCodeFromCountry(): null {
  const { control, setValue, getFieldState } = useFormContext<Values>();
  const country = useWatch({ control, name: 'country' });
  useEffect(() => {
    if (!isPhoneCountry(country) || getFieldState('callingCode').isDirty) return;
    setValue('callingCode', `+${getCountryCallingCode(country)}`);
  }, [country, getFieldState, setValue]);
  return null;
}

/** Choices, then one of the chosen as the default. */
function ListWithDefault({
  list,
  fallback,
  label,
  description,
  defaultLabel,
  options,
}: {
  list: 'currencies' | 'languages';
  fallback: 'defaultCurrency' | 'defaultLanguage';
  label: string;
  description: string;
  defaultLabel: string;
  options: readonly { value: string; label: string }[];
}): ReactNode {
  const { control } = useFormContext<Values>();
  const picked = useWatch({ control, name: list });
  return (
    <>
      <CheckboxGroupField name={list} label={label} description={description} options={options} />
      <SelectField
        name={fallback}
        label={defaultLabel}
        options={options.filter(({ value }) => picked.includes(value))}
        placeholder={tc('console.marketForm.choose')}
      />
    </>
  );
}

/** Time zones from the browser's list, added one at a time, with the default among them. */
function TimeZonesField(): ReactNode {
  const { control, setValue, formState } = useFormContext<Values>();
  const zones = useWatch({ control, name: 'timezones' });
  const [next, setNext] = useState('');
  const all = useMemo(() => timeZones(), []);
  const pickerId = useFieldId('timezones');
  const hintId = useId();
  const message = formState.errors.timezones?.message;
  const change = (list: string[]) => {
    setValue('timezones', list, { shouldDirty: true, shouldValidate: formState.isSubmitted });
  };
  return (
    <>
      <fieldset className="field fieldset" aria-describedby={hintId}>
        <legend className="field-label">{tc('console.marketForm.timezones')}</legend>
        <p id={hintId} className="field-description">
          {tc('console.marketForm.timezonesHint')}
        </p>
        {message && (
          <p className="field-error" role="alert">
            {message}
          </p>
        )}
        {zones.length > 0 && (
          <ul className="stack">
            {zones.map((zone) => (
              <li key={zone} className="cluster">
                <span>{zone}</span>
                <Button
                  variant="quiet"
                  aria-label={tc('console.marketForm.removeZone', { zone })}
                  onClick={() => {
                    change(zones.filter((one) => one !== zone));
                  }}
                >
                  {tc('console.marketForm.remove')}
                </Button>
              </li>
            ))}
          </ul>
        )}
        <div className="cluster">
          <label className="visually-hidden" htmlFor={pickerId}>
            {tc('console.marketForm.addZone')}
          </label>
          <select
            id={pickerId}
            className="select"
            value={next}
            aria-invalid={message ? true : undefined}
            onChange={(event) => {
              setNext(event.target.value);
            }}
          >
            <option value="">{tc('console.marketForm.chooseZone')}</option>
            {all
              .filter((zone) => !zones.includes(zone))
              .map((zone) => (
                <option key={zone} value={zone}>
                  {zone}
                </option>
              ))}
          </select>
          <Button
            variant="secondary"
            isDisabled={next === ''}
            onClick={() => {
              change([...zones, next]);
              setNext('');
            }}
          >
            {tc('console.marketForm.addZone')}
          </Button>
        </div>
      </fieldset>
      <SelectField
        name="defaultTimezone"
        label={tc('console.market.defaultTimezone')}
        options={zones.map((zone) => ({ value: zone, label: zone }))}
        placeholder={tc('console.marketForm.choose')}
      />
    </>
  );
}
