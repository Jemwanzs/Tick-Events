import { describe, expect, it } from 'vitest';

import { formatPercent, formatPercentInput, parsePercent } from './percent';

describe('percentages as basis points', () => {
  it('reads what is typed exactly, in the locale of the person typing', () => {
    expect(parsePercent('2.5', 'en')).toEqual({ ok: true, basisPoints: 250 });
    expect(parsePercent('2,5', 'de')).toEqual({ ok: true, basisPoints: 250 });
    expect(parsePercent(' 0.01 % ', 'en')).toEqual({ ok: true, basisPoints: 1 });
    expect(parsePercent('100', 'en')).toEqual({ ok: true, basisPoints: 10_000 });
    expect(parsePercent('0', 'en')).toEqual({ ok: true, basisPoints: 0 });
    // 0.29 is 0.28999… as a binary fraction; the text is never one.
    expect(parsePercent('0.29', 'en')).toEqual({ ok: true, basisPoints: 29 });
  });

  it('refuses what is not a rate of 0 to 100% in two decimal places', () => {
    expect(parsePercent('', 'en')).toEqual({ ok: false, problem: 'empty' });
    expect(parsePercent('-1', 'en')).toEqual({ ok: false, problem: 'invalid' });
    expect(parsePercent('1.2.3', 'en')).toEqual({ ok: false, problem: 'invalid' });
    expect(parsePercent('.', 'en')).toEqual({ ok: false, problem: 'invalid' });
    expect(parsePercent('2.555', 'en')).toEqual({ ok: false, problem: 'tooPrecise' });
    expect(parsePercent('100.01', 'en')).toEqual({ ok: false, problem: 'tooLarge' });
    expect(parsePercent('1000', 'en')).toEqual({ ok: false, problem: 'tooLarge' });
  });

  it('shows and edits a rate from its digits', () => {
    expect(formatPercent(250, 'en')).toBe('2.5%');
    expect(formatPercent(10_000, 'en')).toBe('100%');
    expect(formatPercent(1, 'en')).toBe('0.01%');
    expect(formatPercentInput(250, 'en')).toBe('2.5');
    expect(formatPercentInput(250, 'de')).toBe('2,5');
    expect(formatPercentInput(400, 'en')).toBe('4');
    expect(formatPercentInput(5, 'en')).toBe('0.05');
  });
});
