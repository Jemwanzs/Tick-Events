import { useMemo, useState, type InputHTMLAttributes, type ReactNode } from 'react';
import { useFormContext } from 'react-hook-form';

import { t } from '../i18n';
import { Button } from '../ui/button';
import { CircleAlert } from '../ui/icons';
import { useFieldId } from './form';
import { timeZones } from './event-time';
import { currencySymbol, formatMoneyInput, parseMoney } from './money';
import { phoneCountries } from './phone';

/** Ids that tie a control to its description and error. */
function useDescribedBy(name: string, hasDescription: boolean, hasError: boolean) {
  const id = useFieldId(name);
  const describedBy = [hasDescription && `${id}-description`, hasError && `${id}-error`]
    .filter(Boolean)
    .join(' ');
  return { id, describedBy: describedBy || undefined };
}

function useFieldError(name: string): string | undefined {
  const {
    formState: { errors },
  } = useFormContext();
  const message = errors[name]?.message;
  return typeof message === 'string' ? message : undefined;
}

function Description({ id, children }: { id: string; children?: ReactNode }): ReactNode {
  if (!children) return null;
  return (
    <p id={`${id}-description`} className="field-description">
      {children}
    </p>
  );
}

/** Shown above the control, so it is not covered by a phone keyboard. Icon and text, not colour alone. */
function ErrorMessage({ id, message }: { id: string; message: string | undefined }): ReactNode {
  if (!message) return null;
  return (
    <p id={`${id}-error`} className="field-error">
      <CircleAlert className="field-error-icon" />
      {message}
    </p>
  );
}

interface CommonProps {
  name: string;
  label: string;
  description?: ReactNode;
  isOptional?: boolean | undefined;
}

function Label({
  htmlFor,
  label,
  isOptional,
}: {
  htmlFor: string;
  label: string;
  isOptional?: boolean | undefined;
}) {
  return (
    <label className="field-label" htmlFor={htmlFor}>
      {label}
      {isOptional && <span className="field-optional"> {t('forms.optional')}</span>}
    </label>
  );
}

export function TextField({
  name,
  label,
  description,
  isOptional,
  type = 'text',
  autoComplete,
  inputMode,
}: CommonProps & {
  type?: 'text' | 'email' | 'url' | 'search';
  autoComplete?: string;
  inputMode?: InputHTMLAttributes<HTMLInputElement>['inputMode'];
}): ReactNode {
  const { register } = useFormContext();
  const error = useFieldError(name);
  const { id, describedBy } = useDescribedBy(name, Boolean(description), Boolean(error));
  return (
    <div className="field">
      <Label htmlFor={id} label={label} isOptional={isOptional} />
      <Description id={id}>{description}</Description>
      <ErrorMessage id={id} message={error} />
      <input
        {...register(name)}
        id={id}
        className="input"
        type={type}
        autoComplete={autoComplete}
        inputMode={inputMode}
        aria-invalid={error ? true : undefined}
        aria-describedby={describedBy}
      />
    </div>
  );
}

/**
 * Several lines of text, such as a message. `maxLength` stops typing at the limit the
 * API keeps, so nobody writes a long text only to have it refused.
 */
export function TextAreaField({
  name,
  label,
  description,
  isOptional,
  rows = 5,
  maxLength,
}: CommonProps & { rows?: number; maxLength?: number }): ReactNode {
  const { register } = useFormContext();
  const error = useFieldError(name);
  const { id, describedBy } = useDescribedBy(name, Boolean(description), Boolean(error));
  return (
    <div className="field">
      <Label htmlFor={id} label={label} isOptional={isOptional} />
      <Description id={id}>{description}</Description>
      <ErrorMessage id={id} message={error} />
      <textarea
        {...register(name)}
        id={id}
        className="input"
        rows={rows}
        maxLength={maxLength}
        aria-invalid={error ? true : undefined}
        aria-describedby={describedBy}
      />
    </div>
  );
}

/**
 * A password. Pasting and password managers work as in any field; the button
 * shows what was typed, for people who cannot check it otherwise.
 */
export function PasswordField({
  name,
  label,
  description,
  autoComplete,
}: Omit<CommonProps, 'isOptional'> & {
  autoComplete: 'current-password' | 'new-password';
}): ReactNode {
  const { register } = useFormContext();
  const error = useFieldError(name);
  const { id, describedBy } = useDescribedBy(name, Boolean(description), Boolean(error));
  const [isShown, setShown] = useState(false);
  return (
    <div className="field">
      <Label htmlFor={id} label={label} />
      <Description id={id}>{description}</Description>
      <ErrorMessage id={id} message={error} />
      <div className="password-input">
        <input
          {...register(name)}
          id={id}
          className="input"
          type={isShown ? 'text' : 'password'}
          autoComplete={autoComplete}
          autoCapitalize="none"
          autoCorrect="off"
          spellCheck={false}
          aria-invalid={error ? true : undefined}
          aria-describedby={describedBy}
        />
        <Button
          variant="secondary"
          // Says which password, where a form has two.
          aria-label={t(isShown ? 'forms.hidePasswordOf' : 'forms.showPasswordOf', { label })}
          onClick={() => {
            setShown(!isShown);
          }}
        >
          {t(isShown ? 'forms.hidePassword' : 'forms.showPassword')}
        </Button>
      </div>
    </div>
  );
}

export interface Option {
  value: string;
  label: string;
}

export function SelectField({
  name,
  label,
  description,
  isOptional,
  options,
  placeholder,
}: CommonProps & { options: readonly Option[]; placeholder?: string }): ReactNode {
  const { register } = useFormContext();
  const error = useFieldError(name);
  const { id, describedBy } = useDescribedBy(name, Boolean(description), Boolean(error));
  return (
    <div className="field">
      <Label htmlFor={id} label={label} isOptional={isOptional} />
      <Description id={id}>{description}</Description>
      <ErrorMessage id={id} message={error} />
      <select
        {...register(name)}
        id={id}
        className="select"
        aria-invalid={error ? true : undefined}
        aria-describedby={describedBy}
      >
        {placeholder !== undefined && <option value="">{placeholder}</option>}
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </div>
  );
}

/** A checkbox, or a switch for a setting that takes effect as a whole (isSwitch). */
export function CheckboxField({
  name,
  label,
  description,
  isSwitch = false,
}: Omit<CommonProps, 'isOptional'> & { isSwitch?: boolean }): ReactNode {
  const { register } = useFormContext();
  const error = useFieldError(name);
  const { id, describedBy } = useDescribedBy(name, Boolean(description), Boolean(error));
  return (
    <div className="field">
      <ErrorMessage id={id} message={error} />
      <div className="check-field" data-switch={isSwitch || undefined}>
        <input
          {...register(name)}
          id={id}
          type="checkbox"
          role={isSwitch ? 'switch' : undefined}
          className={isSwitch ? 'switch' : 'checkbox'}
          aria-invalid={error ? true : undefined}
          aria-describedby={describedBy}
        />
        <label htmlFor={id}>{label}</label>
      </div>
      <Description id={id}>{description}</Description>
    </div>
  );
}

/** Choices under a heading of their own, inside one field. */
export interface OptionGroup {
  label: string;
  options: readonly Option[];
}

type ChoicesProps = Omit<CommonProps, 'isOptional'> & { options: readonly Option[] };

/** One of a few choices. */
export function RadioGroupField({ options, ...props }: ChoicesProps): ReactNode {
  return <Choices {...props} groups={[{ label: '', options }]} type="radio" />;
}

/**
 * Any number of choices. The value is a list, so it must start as one. Many choices
 * may come in groups, each with its heading, and still make one field.
 */
export function CheckboxGroupField({
  options,
  groups,
  ...props
}: Omit<CommonProps, 'isOptional'> &
  (
    | { options: readonly Option[]; groups?: never }
    | { groups: readonly OptionGroup[]; options?: never }
  )): ReactNode {
  return <Choices {...props} groups={groups ?? [{ label: '', options }]} type="checkbox" />;
}

function Choices({
  name,
  label,
  description,
  groups,
  type,
}: Omit<CommonProps, 'isOptional'> & {
  groups: readonly OptionGroup[];
  type: 'radio' | 'checkbox';
}): ReactNode {
  const { register } = useFormContext();
  const error = useFieldError(name);
  const { id, describedBy } = useDescribedBy(name, Boolean(description), Boolean(error));
  // The summary links to the first choice of all.
  const first = groups.find((group) => group.options.length > 0)?.options[0]?.value;
  const choice = (option: Option) => {
    const own = option.value === first ? id : `${id}-${option.value}`;
    return (
      <div key={option.value} className="check-field">
        <input
          {...register(name)}
          id={own}
          type={type}
          className={type}
          value={option.value}
          aria-invalid={error ? true : undefined}
        />
        <label htmlFor={own}>{option.label}</label>
      </div>
    );
  };
  return (
    <fieldset className="field fieldset" aria-describedby={describedBy}>
      <legend className="field-label">{label}</legend>
      <Description id={id}>{description}</Description>
      <ErrorMessage id={id} message={error} />
      {groups.map((group) =>
        group.label === '' ? (
          <div key="" className="choice-list">
            {group.options.map(choice)}
          </div>
        ) : (
          <fieldset key={group.label} className="fieldset choice-group">
            <legend className="field-sublabel">{group.label}</legend>
            <div className="choice-list">{group.options.map(choice)}</div>
          </fieldset>
        ),
      )}
    </fieldset>
  );
}

/** One choice of a TimedChoicesField, with the end it may have. */
export interface TimedChoice {
  on: boolean;
  /** YYYY-MM-DD, or empty for no end. */
  date: string;
  /** HH:mm, or empty for no end. */
  time: string;
}

/**
 * Any number of choices, each of which may end at a date and time in the given zone,
 * such as a role given for one weekend. The value is a list in the order of the
 * options; the schema timedChoices turns it into what was chosen.
 */
export function TimedChoicesField({
  name,
  label,
  description,
  options,
  timeZone,
}: ChoicesProps & { timeZone: string }): ReactNode {
  const { register, watch } = useFormContext();
  const error = useFieldError(name);
  const { id, describedBy } = useDescribedBy(name, true, Boolean(error));
  const values = watch(name) as readonly TimedChoice[] | undefined;
  return (
    <fieldset className="field fieldset" aria-describedby={describedBy}>
      <legend className="field-label">{label}</legend>
      <Description id={id}>
        {description} {t('forms.timedChoice.zone', { zone: timeZone.replaceAll('_', ' ') })}
      </Description>
      <ErrorMessage id={id} message={error} />
      <div className="choice-list">
        {options.map((option, index) => {
          const own = index === 0 ? id : `${id}-${String(index)}`;
          return (
            <div key={option.value} className="timed-choice">
              <div className="check-field">
                <input
                  {...register(`${name}.${String(index)}.on`)}
                  id={own}
                  type="checkbox"
                  className="checkbox"
                  aria-invalid={error ? true : undefined}
                />
                <label htmlFor={own}>{option.label}</label>
              </div>
              {values?.[index]?.on && (
                <div className="field-row timed-choice-end">
                  <div className="field">
                    <label className="field-sublabel" htmlFor={`${own}-date`}>
                      {t('forms.timedChoice.date')}
                      <span className="visually-hidden"> {option.label}</span>{' '}
                      <span className="field-optional">{t('forms.optional')}</span>
                    </label>
                    <input
                      {...register(`${name}.${String(index)}.date`)}
                      id={`${own}-date`}
                      className="input"
                      type="date"
                    />
                  </div>
                  <div className="field">
                    <label className="field-sublabel" htmlFor={`${own}-time`}>
                      {t('forms.time')}
                      <span className="visually-hidden"> {option.label}</span>
                    </label>
                    <input
                      {...register(`${name}.${String(index)}.time`)}
                      id={`${own}-time`}
                      className="input"
                      type="time"
                    />
                  </div>
                </div>
              )}
            </div>
          );
        })}
      </div>
    </fieldset>
  );
}

/**
 * An amount in a given currency. The value stays as the typed text; the schema
 * turns it into minor units (moneyAmount). Leaving the field tidies a valid
 * amount into the locale's format.
 */
export function MoneyField({
  name,
  label,
  description,
  isOptional,
  currency,
  locale,
}: CommonProps & { currency: string; locale: string }): ReactNode {
  const { register, getValues, setValue } = useFormContext();
  const error = useFieldError(name);
  const { id, describedBy } = useDescribedBy(name, Boolean(description), Boolean(error));
  const symbol = currencySymbol(currency, locale);
  return (
    <div className="field">
      <Label htmlFor={id} label={label} isOptional={isOptional} />
      <Description id={id}>{description}</Description>
      <ErrorMessage id={id} message={error} />
      <div className="input-group">
        <span className="input-affix" aria-hidden="true">
          {symbol}
        </span>
        <input
          {...register(name, {
            onBlur: () => {
              const parsed = parseMoney(String(getValues(name)), currency, locale);
              if (parsed.ok) {
                setValue(name, formatMoneyInput(parsed.minor, currency, locale), {
                  shouldValidate: true,
                });
              }
            },
          })}
          id={id}
          className="input"
          inputMode="decimal"
          autoComplete="off"
          aria-invalid={error ? true : undefined}
          aria-describedby={[describedBy, `${id}-currency`].filter(Boolean).join(' ')}
        />
        <span id={`${id}-currency`} className="input-affix">
          {currency}
        </span>
      </div>
    </div>
  );
}

export interface PhoneValue {
  country: string;
  number: string;
}

/** A country and a number. The schema stores it in E.164 form (phoneNumber). */
export function PhoneField({
  name,
  label,
  description,
  isOptional,
  locale,
}: CommonProps & { locale: string }): ReactNode {
  const { register } = useFormContext();
  const error = useFieldError(name);
  const { id, describedBy } = useDescribedBy(name, Boolean(description), Boolean(error));
  const countries = useMemo(() => phoneCountries(locale), [locale]);
  return (
    <fieldset className="field fieldset">
      <legend className="field-label">
        {label}
        {isOptional && <span className="field-optional"> {t('forms.optional')}</span>}
      </legend>
      <Description id={id}>{description}</Description>
      <ErrorMessage id={id} message={error} />
      <div className="field-row">
        <div className="field">
          <label className="field-sublabel" htmlFor={id}>
            {t('forms.country')}
          </label>
          <select
            {...register(`${name}.country`)}
            id={id}
            className="select"
            autoComplete="tel-country-code"
            aria-invalid={error ? true : undefined}
            aria-describedby={describedBy}
          >
            <option value="">{t('forms.chooseCountry')}</option>
            {countries.map((country) => (
              <option key={country.code} value={country.code}>
                {country.name} (+{country.callingCode})
              </option>
            ))}
          </select>
        </div>
        <div className="field">
          <label className="field-sublabel" htmlFor={`${id}-number`}>
            {t('forms.phoneNumber')}
          </label>
          <input
            {...register(`${name}.number`)}
            id={`${id}-number`}
            className="input"
            type="tel"
            autoComplete="tel"
            aria-invalid={error ? true : undefined}
            aria-describedby={describedBy}
          />
        </div>
      </div>
    </fieldset>
  );
}

export interface EventTimeInput {
  date: string;
  time: string;
  timeZone: string;
}

/** A date, a time and the IANA zone they belong to. The schema adds the instant (eventTime). */
export function EventTimeField({
  name,
  label,
  description,
}: Omit<CommonProps, 'isOptional'>): ReactNode {
  const { register } = useFormContext();
  const error = useFieldError(name);
  const { id, describedBy } = useDescribedBy(name, Boolean(description), Boolean(error));
  const zones = useMemo(() => timeZones(), []);
  return (
    <fieldset className="field fieldset">
      <legend className="field-label">{label}</legend>
      <Description id={id}>{description}</Description>
      <ErrorMessage id={id} message={error} />
      <div className="field-row">
        <div className="field">
          <label className="field-sublabel" htmlFor={id}>
            {t('forms.date')}
          </label>
          <input
            {...register(`${name}.date`)}
            id={id}
            className="input"
            type="date"
            aria-invalid={error ? true : undefined}
            aria-describedby={describedBy}
          />
        </div>
        <div className="field">
          <label className="field-sublabel" htmlFor={`${id}-time`}>
            {t('forms.time')}
          </label>
          <input
            {...register(`${name}.time`)}
            id={`${id}-time`}
            className="input"
            type="time"
            aria-invalid={error ? true : undefined}
            aria-describedby={describedBy}
          />
        </div>
        <div className="field">
          <label className="field-sublabel" htmlFor={`${id}-zone`}>
            {t('forms.timeZone')}
          </label>
          <select
            {...register(`${name}.timeZone`)}
            id={`${id}-zone`}
            className="select"
            aria-invalid={error ? true : undefined}
            aria-describedby={describedBy}
          >
            <option value="">{t('forms.chooseTimeZone')}</option>
            {zones.map((zone) => (
              <option key={zone} value={zone}>
                {zone.replaceAll('_', ' ')}
              </option>
            ))}
          </select>
        </div>
      </div>
    </fieldset>
  );
}
