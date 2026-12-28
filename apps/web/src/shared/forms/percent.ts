/**
 * Percentages entered and shown in the browser, held as whole basis points as in the API:
 * 2.5% is 250 (D-149). Text is converted by moving the decimal point in the text itself,
 * as for money, so no binary fraction ever holds a rate.
 */

/** 100% in basis points. */
export const WHOLE = 10_000;

export type RateProblem = 'empty' | 'invalid' | 'tooPrecise' | 'tooLarge';

export type ParsedRate = { ok: true; basisPoints: number } | { ok: false; problem: RateProblem };

function decimalSeparator(locale: string): string {
  return (
    new Intl.NumberFormat(locale).formatToParts(1.5).find((part) => part.type === 'decimal')
      ?.value ?? '.'
  );
}

/** Reads a percentage typed in the user's locale, such as "2.5" or "2,5", up to 100 and two decimal places. */
export function parsePercent(text: string, locale: string): ParsedRate {
  const cleaned = text.replace(/[\s\u00a0\u202f%]/g, '');
  if (cleaned === '') return { ok: false, problem: 'empty' };
  const [whole = '', fraction = '', extra] = cleaned.split(decimalSeparator(locale));
  if (extra !== undefined || !/^\d*$/.test(whole) || !/^\d*$/.test(fraction)) {
    return { ok: false, problem: 'invalid' };
  }
  if (whole === '' && fraction === '') return { ok: false, problem: 'invalid' };
  if (fraction.length > 2) return { ok: false, problem: 'tooPrecise' };
  if (whole.replace(/^0+/, '').length > 3) return { ok: false, problem: 'tooLarge' };
  const basisPoints = Number.parseInt(`${whole || '0'}${fraction.padEnd(2, '0')}`, 10);
  if (basisPoints > WHOLE) return { ok: false, problem: 'tooLarge' };
  return { ok: true, basisPoints };
}

/** Shows basis points as a percentage in the user's locale: 250 is "2.5%". */
export function formatPercent(basisPoints: number, locale: string): string {
  if (!Number.isSafeInteger(basisPoints)) throw new RangeError('Rates are whole basis points');
  const digits = String(Math.abs(basisPoints)).padStart(5, '0');
  const fraction = `${basisPoints < 0 ? '-' : ''}${digits.slice(0, -4)}.${digits.slice(-4)}`;
  return new Intl.NumberFormat(locale, { style: 'percent', maximumFractionDigits: 2 }).format(
    fraction as `${number}`,
  );
}

/** The rate for editing, without the percent sign: 250 is "2.5" in English. */
export function formatPercentInput(basisPoints: number, locale: string): string {
  const whole = Math.trunc(basisPoints / 100);
  const fraction = String(basisPoints % 100)
    .padStart(2, '0')
    .replace(/0+$/, '');
  return fraction ? `${String(whole)}${decimalSeparator(locale)}${fraction}` : String(whole);
}
