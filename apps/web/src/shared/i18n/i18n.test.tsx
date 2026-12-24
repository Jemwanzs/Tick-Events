import {
  isArgumentElement,
  isDateElement,
  isNumberElement,
  isPluralElement,
  isSelectElement,
  isTagElement,
  isTimeElement,
  parse,
  type MessageFormatElement,
} from '@formatjs/icu-messageformat-parser';
import { render } from '@testing-library/react';
import { createIntl, type PrimitiveType } from 'react-intl';
import { describe, expect, it } from 'vitest';

import account from './en.account.json';
import consoleText from './en.console.json';
import developer from './en.developer.json';
import english from './en.json';
import { chooseLocale, t, tRich } from './index';
import { stretchCatalogue, stretchText } from './pseudo';

const catalogues = {
  'en.json': english,
  'en.account.json': account,
  'en.console.json': consoleText,
  'en.developer.json': developer,
} as Record<string, Record<string, string>>;

/** Sample values for every argument and tag a message uses. */
function sampleValues(elements: MessageFormatElement[], values: Record<string, unknown> = {}) {
  for (const element of elements) {
    if (isNumberElement(element) || isPluralElement(element)) values[element.value] = 1;
    else if (isDateElement(element) || isTimeElement(element)) values[element.value] = new Date(0);
    else if (isArgumentElement(element)) values[element.value] = '';
    if (isSelectElement(element)) values[element.value] = 'other';
    if (isPluralElement(element) || isSelectElement(element)) {
      for (const option of Object.values(element.options)) sampleValues(option.value, values);
    }
    if (isTagElement(element)) {
      values[element.value] = (chunks: string[]) => chunks.join('');
      sampleValues(element.children, values);
    }
  }
  return values as Record<string, PrimitiveType>;
}

describe('the catalogues', () => {
  it.each(Object.keys(catalogues))('%s has only valid ICU messages', (file) => {
    for (const [id, message] of Object.entries(catalogues[file] ?? {})) {
      expect(() => parse(message), id).not.toThrow();
    }
  });

  it('share no message id, so none can replace the text of another', () => {
    const ids = Object.values(catalogues).flatMap((catalogue) => Object.keys(catalogue));
    expect(ids.filter((id, index) => ids.indexOf(id) !== index)).toEqual([]);
  });

  it('keep the apostrophe in the product name', () => {
    expect(t('product')).toBe("Tick'Events");
  });
});

describe('formatting', () => {
  it('formats numbers in the locale', () => {
    expect(t('register.pageOf', { page: 1200, pages: 3 })).toBe('Page 1,200 of 3');
  });

  it('chooses the plural form', () => {
    expect(t('forms.problems.tooLong', { max: 1 })).toBe('Use 1 character or fewer');
    expect(t('forms.problems.tooLong', { max: 200 })).toBe('Use 200 characters or fewer');
  });

  it('puts markup around part of a message', () => {
    const { container } = render(
      <p>
        {tRich('unavailable.reference', {
          reference: 'REF-1',
          code: (chunks) => <code>{chunks}</code>,
        })}
      </p>,
    );
    expect(container.textContent).toBe('Reference: REF-1');
    expect(container.querySelector('code')?.textContent).toBe('REF-1');
  });

  it('fails loudly in developer builds when a value is missing', () => {
    expect(() => t('register.detailsFor')).toThrow();
  });
});

describe('chooseLocale', () => {
  it('takes the first language that has a catalogue, keeping its region', () => {
    expect(chooseLocale(['fr-FR', 'en-GB', 'en-US'])).toBe('en-GB');
  });

  it('falls back to English when no language matches', () => {
    expect(chooseLocale(['fr-FR', 'de'])).toBe('en');
    expect(chooseLocale([])).toBe('en');
  });

  it('skips tags that are not valid', () => {
    expect(chooseLocale(['not a tag!', 'en-IN'])).toBe('en-IN');
  });
});

describe('the pseudo-language', () => {
  it('lengthens and accents words, leaving other characters', () => {
    expect(stretchText('Save 2 items.')).toBe('Šàvéšà 2 îtémšîté.');
  });

  it.each(Object.keys(catalogues))('makes every message of %s at least 40%% longer', (file) => {
    const catalogue = catalogues[file] ?? {};
    const stretched = stretchCatalogue(catalogue);
    const plain = createIntl({ locale: 'en', messages: catalogue });
    const pseudo = createIntl({ locale: 'en', messages: stretched });
    for (const [id, message] of Object.entries(catalogue)) {
      // Values are not translated, so measure the catalogue's own text: empty strings, short numbers.
      const values = sampleValues(parse(message));
      const before = plain.formatMessage({ id }, values);
      const after = pseudo.formatMessage({ id }, values);
      expect(after.length, `${id}: ${after}`).toBeGreaterThanOrEqual(before.length * 1.4);
    }
  });

  it('keeps placeholders and plural rules', () => {
    const pseudo = createIntl({ locale: 'en', messages: stretchCatalogue(english) });
    expect(pseudo.formatMessage({ id: 'register.detailsFor' }, { name: 'Ada' })).toContain('Ada');
    expect(pseudo.formatMessage({ id: 'forms.problems.tooLong' }, { max: 1 })).toMatch(
      /^\[.*1 .*\]$/,
    );
  });
});
