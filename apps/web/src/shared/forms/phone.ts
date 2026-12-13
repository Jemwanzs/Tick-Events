import {
  getCountries,
  getCountryCallingCode,
  parsePhoneNumberFromString,
  type CountryCode,
} from 'libphonenumber-js/min';

/**
 * Phone numbers are entered with a country and stored in E.164 form, such as
 * +442071838750 (GLOBALIZATION). No country is assumed: the caller passes the
 * market's default, if there is one. The "min" metadata checks lengths and
 * leading digits, which is enough to catch typing mistakes; only a message that
 * arrives proves a number works.
 */

export interface PhoneCountry {
  code: CountryCode;
  name: string;
  callingCode: string;
}

/** Countries named in the user's language, in that language's order. */
export function phoneCountries(locale: string): PhoneCountry[] {
  const names = new Intl.DisplayNames([locale], { type: 'region' });
  const collator = new Intl.Collator(locale);
  return getCountries()
    .map((code) => ({
      code,
      name: names.of(code) ?? code,
      callingCode: getCountryCallingCode(code),
    }))
    .sort((one, two) => collator.compare(one.name, two.name));
}

export function isPhoneCountry(code: string): code is CountryCode {
  return (getCountries() as string[]).includes(code);
}

export type PhoneProblem = 'empty' | 'noCountry' | 'invalid';

export type ParsedPhone = { ok: true; e164: string } | { ok: false; problem: PhoneProblem };

/** A number starting with + needs no country; anything else is read in the chosen country. */
export function parsePhone(number: string, country: string): ParsedPhone {
  const text = number.trim();
  if (text === '') return { ok: false, problem: 'empty' };
  let parsed;
  if (text.startsWith('+')) parsed = parsePhoneNumberFromString(text);
  else if (isPhoneCountry(country)) parsed = parsePhoneNumberFromString(text, country);
  else return { ok: false, problem: 'noCountry' };
  if (!parsed?.isValid()) return { ok: false, problem: 'invalid' };
  return { ok: true, e164: parsed.number };
}
