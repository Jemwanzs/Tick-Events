import { readFileSync } from 'node:fs';

import { describe, expect, test } from 'vitest';

import * as v from 'valibot';

import { resolveEventTime, formatEventTime, localDateTime } from './event-time';
import { formatMoney, formatMoneyInput, minorDigits, minorToDecimal, parseMoney } from './money';
import { parsePhone, phoneCountries } from './phone';
import { timedChoices } from './schemas';

describe('money', () => {
  test.each([
    ['1,234.50', 'USD', 'en-US', 123450],
    ['1234.5', 'USD', 'en-US', 123450],
    ['.5', 'USD', 'en-US', 50],
    ['0.05', 'USD', 'en-US', 5],
    ['1.234,50', 'EUR', 'de-DE', 123450],
    ['1\u202f234,50', 'EUR', 'fr-FR', 123450],
    ['1 234,50', 'EUR', 'fr-FR', 123450],
    ['1,500', 'UGX', 'en-UG', 1500],
    ['1.234', 'KWD', 'en-US', 1234],
    ['9007199254740991', 'JPY', 'en-US', 9007199254740991],
  ])('reads %s %s in %s as %s minor units', (text, currency, locale, minor) => {
    expect(parseMoney(text, currency, locale)).toEqual({ ok: true, minor });
  });

  test.each([
    ['', 'empty'],
    ['   ', 'empty'],
    ['abc', 'invalid'],
    ['-5', 'invalid'],
    ['1.2.3', 'invalid'],
    ['.', 'invalid'],
    ['1.005', 'tooPrecise'],
    ['90071992547409.92', 'tooLarge'],
    ['99999999999999999999', 'tooLarge'],
  ])('refuses "%s" as %s', (text, problem) => {
    expect(parseMoney(text, 'USD', 'en-US')).toEqual({ ok: false, problem });
  });

  test('zero-decimal currencies refuse fractions', () => {
    expect(parseMoney('1500.5', 'UGX', 'en-US')).toEqual({ ok: false, problem: 'tooPrecise' });
  });

  test('builds decimals from digits, never by dividing', () => {
    expect(minorToDecimal(5, 'USD')).toBe('0.05');
    expect(minorToDecimal(-5, 'USD')).toBe('-0.05');
    expect(minorToDecimal(1500, 'UGX')).toBe('1500');
    expect(minorToDecimal(1, 'KWD')).toBe('0.001');
    expect(minorToDecimal(9007199254740991, 'USD')).toBe('90071992547409.91');
    expect(() => minorToDecimal(1.5, 'USD')).toThrow(RangeError);
  });

  test('formats in the user locale', () => {
    expect(formatMoney(123450, 'USD', 'en-US')).toBe('$1,234.50');
    expect(formatMoney(9007199254740991, 'USD', 'en-US')).toBe('$90,071,992,547,409.91');
    expect(formatMoneyInput(123450, 'EUR', 'de-DE')).toBe('1.234,50');
    expect(formatMoneyInput(1500, 'UGX', 'en-US')).toBe('1,500');
  });

  test("decimal places agree with the backend's currency table", () => {
    // Tests run from apps/web.
    const rust = readFileSync('../../backend/crates/core/src/money.rs', 'utf8');
    const table = [...rust.matchAll(/\("([A-Z]{3})", (\d)\)/g)];
    expect(table.length).toBeGreaterThan(30);
    for (const [, code = '', digits = ''] of table) {
      expect(minorDigits(code), code).toBe(Number(digits));
    }
  });
});

describe('event time', () => {
  test('keeps the local time and zone, and works out the UTC instant', () => {
    expect(resolveEventTime('2027-07-01', '19:00', 'Europe/London')).toEqual({
      ok: true,
      value: {
        local: '2027-07-01T19:00',
        timeZone: 'Europe/London',
        instant: '2027-07-01T18:00:00Z',
      },
    });
    expect(resolveEventTime('2027-01-15', '19:00', 'Europe/London')).toMatchObject({
      value: { instant: '2027-01-15T19:00:00Z' },
    });
    expect(resolveEventTime('2027-07-01', '19:00', 'America/New_York')).toMatchObject({
      value: { instant: '2027-07-01T23:00:00Z' },
    });
    expect(resolveEventTime('2027-07-01', '19:00', 'UTC')).toMatchObject({
      value: { instant: '2027-07-01T19:00:00Z' },
    });
  });

  test('refuses a time the clocks skip', () => {
    expect(resolveEventTime('2027-03-28', '01:30', 'Europe/London')).toEqual({
      ok: false,
      problem: 'skipped',
    });
    expect(resolveEventTime('2027-03-14', '02:30', 'America/New_York')).toEqual({
      ok: false,
      problem: 'skipped',
    });
  });

  test('refuses a time that happens twice', () => {
    expect(resolveEventTime('2027-10-31', '01:30', 'Europe/London')).toEqual({
      ok: false,
      problem: 'repeated',
    });
    expect(resolveEventTime('2027-11-07', '01:30', 'America/New_York')).toEqual({
      ok: false,
      problem: 'repeated',
    });
  });

  test('refuses missing, malformed and unknown values', () => {
    expect(resolveEventTime('', '19:00', 'UTC')).toEqual({ ok: false, problem: 'empty' });
    expect(resolveEventTime('2027-02-30', '19:00', 'UTC')).toEqual({
      ok: false,
      problem: 'invalid',
    });
    expect(resolveEventTime('2027-02-01', '7pm', 'UTC')).toEqual({ ok: false, problem: 'invalid' });
    expect(resolveEventTime('2027-02-01', '19:00', 'Mars/Olympus')).toEqual({
      ok: false,
      problem: 'unknownZone',
    });
  });

  test('shows the time in its own zone, naming the zone', () => {
    const value = {
      local: '2027-07-01T19:00',
      timeZone: 'Europe/London',
      instant: '2027-07-01T18:00:00Z',
    };
    // Punctuation between the date and time differs between browser versions.
    const shown = formatEventTime(value, 'en-GB');
    expect(shown).toContain('1 July 2027');
    expect(shown).toContain('19:00');
    expect(shown.endsWith('(Europe/London, GMT+1)')).toBe(true);
  });
});

describe('choices that may end', () => {
  const options = [
    { value: 'support', label: 'Support' },
    { value: 'finance', label: 'Finance' },
  ];
  const now = () => new Date('2030-01-01T00:00:00Z');
  const schema = timedChoices(options, 'Asia/Tokyo', now);
  const read = (...values: { on: boolean; date?: string; time?: string }[]) =>
    v.safeParse(
      schema,
      values.map(({ on, date = '', time = '' }) => ({ on, date, time })),
    );
  const problem = (result: ReturnType<typeof read>) => result.issues?.[0]?.message;

  test('gives what is ticked, for good or until a time in the zone given', () => {
    expect(read({ on: true }, { on: true, date: '2030-02-01', time: '09:00' }).output).toEqual([
      { value: 'support', until: null },
      { value: 'finance', until: '2030-02-01T00:00:00Z' },
    ]);
  });

  test('leaves out what is not ticked, whatever its end says', () => {
    expect(read({ on: false, date: '2030-02-01', time: '09:00' }, { on: false }).output).toEqual(
      [],
    );
  });

  test.each([
    [{ date: '2030-02-01' }, 'Give both a date and a time for when Support ends, or neither'],
    [{ time: '09:00' }, 'Give both a date and a time for when Support ends, or neither'],
    [{ date: '2030-01-01', time: '08:59' }, 'Support must end later than now'],
  ])('refuses an end of %o', (end, message) => {
    expect(problem(read({ on: true, ...end }, { on: false }))).toBe(message);
  });

  test('shows an end as the date and time it is in a zone', () => {
    expect(localDateTime('2030-02-01T00:00:00Z', 'Asia/Tokyo')).toEqual({
      date: '2030-02-01',
      time: '09:00',
    });
    expect(localDateTime('2030-02-01T00:00:00Z', 'America/New_York')).toEqual({
      date: '2030-01-31',
      time: '19:00',
    });
  });
});

describe('phone', () => {
  test('stores numbers in E.164 form', () => {
    expect(parsePhone('020 7183 8750', 'GB')).toEqual({ ok: true, e164: '+442071838750' });
    expect(parsePhone('(201) 555-0123', 'US')).toEqual({ ok: true, e164: '+12015550123' });
    expect(parsePhone('0712 123456', 'KE')).toEqual({ ok: true, e164: '+254712123456' });
    // An international number needs no country, and ignores the one chosen.
    expect(parsePhone('+44 20 7183 8750', '')).toEqual({ ok: true, e164: '+442071838750' });
    expect(parsePhone('+44 20 7183 8750', 'US')).toEqual({ ok: true, e164: '+442071838750' });
  });

  test('refuses what it cannot read', () => {
    expect(parsePhone('', 'GB')).toEqual({ ok: false, problem: 'empty' });
    expect(parsePhone('020 7183 8750', '')).toEqual({ ok: false, problem: 'noCountry' });
    expect(parsePhone('020 7183 8750', 'XX')).toEqual({ ok: false, problem: 'noCountry' });
    expect(parsePhone('123', 'GB')).toEqual({ ok: false, problem: 'invalid' });
    expect(parsePhone('not a number', 'GB')).toEqual({ ok: false, problem: 'invalid' });
  });

  test('lists countries in the user language with calling codes', () => {
    const countries = phoneCountries('en');
    expect(countries.length).toBeGreaterThan(200);
    expect(countries.find((country) => country.code === 'GB')).toEqual({
      code: 'GB',
      name: 'United Kingdom',
      callingCode: '44',
    });
    expect(phoneCountries('fr').find((country) => country.code === 'DE')?.name).toBe('Allemagne');
  });
});
