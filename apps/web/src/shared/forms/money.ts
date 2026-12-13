/**
 * Money entered and shown in the browser. Amounts are whole minor units with an
 * ISO 4217 code, as in the API. Text is converted to minor units by moving the
 * decimal point in the text itself, so no binary fraction ever holds an amount.
 */

/** Matches the backend's MAX_MINOR_UNITS: the largest integer JavaScript holds exactly. */
export const MAX_MINOR_UNITS = Number.MAX_SAFE_INTEGER;

/** Decimal places of a currency, from the browser's ISO 4217 data. */
export function minorDigits(currency: string): number {
  return (
    new Intl.NumberFormat('en', { style: 'currency', currency }).resolvedOptions()
      .maximumFractionDigits ?? 2
  );
}

function separators(locale: string): { decimal: string; group: string } {
  const parts = new Intl.NumberFormat(locale).formatToParts(12345.6);
  return {
    decimal: parts.find((part) => part.type === 'decimal')?.value ?? '.',
    group: parts.find((part) => part.type === 'group')?.value ?? ',',
  };
}

export type MoneyProblem = 'empty' | 'invalid' | 'tooPrecise' | 'tooLarge';

export type ParsedMoney = { ok: true; minor: number } | { ok: false; problem: MoneyProblem };

/**
 * Reads an amount typed in the user's locale, such as "1,234.50" in English or
 * "1.234,50" in German. Negative amounts are refused: forms enter prices and
 * limits, and refunds have their own flow.
 */
export function parseMoney(text: string, currency: string, locale: string): ParsedMoney {
  const digits = minorDigits(currency);
  const { decimal, group } = separators(locale);
  // Spaces of every kind are group separators in some locales.
  let cleaned = text.replace(/[\s\u00a0\u202f]/g, '');
  if (cleaned === '') return { ok: false, problem: 'empty' };
  cleaned = cleaned.split(group).join('');

  const [whole = '', fraction = '', extra] = cleaned.split(decimal);
  if (extra !== undefined || !/^\d*$/.test(whole) || !/^\d*$/.test(fraction)) {
    return { ok: false, problem: 'invalid' };
  }
  if (whole === '' && fraction === '') return { ok: false, problem: 'invalid' };
  if (fraction.length > digits) return { ok: false, problem: 'tooPrecise' };

  const minorText = (whole + fraction.padEnd(digits, '0')).replace(/^0+(?=\d)/, '');
  if (minorText.length > String(MAX_MINOR_UNITS).length) return { ok: false, problem: 'tooLarge' };
  const minor = Number.parseInt(minorText, 10);
  if (!Number.isSafeInteger(minor)) return { ok: false, problem: 'tooLarge' };
  return { ok: true, minor };
}

/** The amount as a plain decimal string, such as "1234.50", built from the digits. */
export function minorToDecimal(minor: number, currency: string): string {
  if (!Number.isSafeInteger(minor)) throw new RangeError('Money must be whole minor units');
  const digits = minorDigits(currency);
  const sign = minor < 0 ? '-' : '';
  const text = String(Math.abs(minor)).padStart(digits + 1, '0');
  if (digits === 0) return sign + text;
  return `${sign}${text.slice(0, -digits)}.${text.slice(-digits)}`;
}

/** Shows an amount in the user's locale. Intl reads the decimal string exactly. */
export function formatMoney(minor: number, currency: string, locale: string): string {
  const format = new Intl.NumberFormat(locale, { style: 'currency', currency });
  return format.format(minorToDecimal(minor, currency) as `${number}`);
}

/** The amount for editing: locale separators, no currency symbol. */
export function formatMoneyInput(minor: number, currency: string, locale: string): string {
  const digits = minorDigits(currency);
  const format = new Intl.NumberFormat(locale, {
    minimumFractionDigits: digits,
    maximumFractionDigits: digits,
  });
  return format.format(minorToDecimal(minor, currency) as `${number}`);
}

/** The currency's symbol in this locale, shown beside the field. */
export function currencySymbol(currency: string, locale: string): string {
  return (
    new Intl.NumberFormat(locale, { style: 'currency', currency })
      .formatToParts(0)
      .find((part) => part.type === 'currency')?.value ?? currency
  );
}
