import type { MessageFormatElement } from '@formatjs/icu-messageformat-parser';
import type { ReactNode } from 'react';
import { createIntl, createIntlCache, type IntlShape, type PrimitiveType } from 'react-intl';

import english from './en.json';
import { PSEUDO_LOCALE, stretchCatalogue } from './pseudo';

/**
 * Interface text and the locale it is shown in. Messages use ICU message
 * format (plurals, numbers, placeholders) and live in the JSON catalogues
 * beside this file; components never hold text of their own.
 *
 * The locale is chosen once, at start. Text, numbers and dates follow the same
 * locale, so a sentence never mixes one language's words with another's
 * number format. A language switcher would rebuild it and re-render.
 */

/** Languages that have a catalogue. */
export const LANGUAGES = ['en'] as const;
const FALLBACK = 'en';

export type MessageId = keyof typeof english;
type Values = Record<string, PrimitiveType>;
type RichValues = Record<string, PrimitiveType | ReactNode | ((chunks: ReactNode[]) => ReactNode)>;

/**
 * The first of the person's languages that has a catalogue, keeping its region
 * (en-GB, en-IN) for number and date conventions. No region is assumed.
 */
export function chooseLocale(preferred: readonly string[]): string {
  for (const tag of preferred) {
    try {
      const locale = new Intl.Locale(tag);
      if ((LANGUAGES as readonly string[]).includes(locale.language)) return locale.toString();
    } catch {
      // Not a valid language tag: try the next.
    }
  }
  return FALLBACK;
}

/** Developer builds can show the pseudo-language, to check longer text: ?locale=en-XA. */
const pseudo =
  __DIAGNOSTICS__ && new URLSearchParams(window.location.search).get('locale') === PSEUDO_LOCALE;

const locale = pseudo ? PSEUDO_LOCALE : chooseLocale(navigator.languages);
const cache = createIntlCache();
let catalogue: Record<string, string> = { ...english };
let intl = build();

function build(): IntlShape {
  const messages: Record<string, string> | Record<string, MessageFormatElement[]> = pseudo
    ? stretchCatalogue(catalogue)
    : catalogue;
  return createIntl(
    {
      locale,
      defaultLocale: FALLBACK,
      messages,
      onError(error) {
        // A missing message or value is a defect: developer builds and tests fail on it.
        if (__DIAGNOSTICS__) throw error;
        console.error(error.message);
      },
    },
    cache,
  );
}

/** Adds a catalogue that loads with its pages, such as the developer pages' text. */
export function addMessages(messages: Record<string, string>): void {
  catalogue = { ...catalogue, ...messages };
  intl = build();
}

/** The locale for formatting numbers, money and dates: the same one as the text. */
export function currentLocale(): string {
  return intl.locale;
}

/** For the catalogues of pages that load later; see developer.ts. */
export function translate(id: string, values?: Values): string {
  return intl.formatMessage({ id }, values);
}

/** Text from the main catalogue. */
export function t(id: MessageId, values?: Values): string {
  return translate(id, values);
}

/** Text with markup, such as `<code>` around a reference. */
export function tRich(id: MessageId, values: RichValues): ReactNode {
  return intl.formatMessage({ id }, values as Record<string, PrimitiveType>);
}
