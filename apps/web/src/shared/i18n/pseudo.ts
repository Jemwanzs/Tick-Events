import {
  isLiteralElement,
  isPluralElement,
  isSelectElement,
  isTagElement,
  parse,
  TYPE,
  type MessageFormatElement,
} from '@formatjs/icu-messageformat-parser';

/**
 * A pseudo-language for checking layouts with longer text. Every word grows by
 * half (rounded up) and gains accents, and each message is wrapped in brackets,
 * so most messages are well over 40% longer, cut-off text shows as a missing
 * bracket, and text that skipped the catalogue stays plain. Placeholders and
 * plural rules are kept. Developer builds only.
 */
export const PSEUDO_LOCALE = 'en-XA';

const ACCENTS: Record<string, string> = {
  a: 'à',
  c: 'ç',
  e: 'é',
  i: 'î',
  n: 'ñ',
  o: 'ö',
  s: 'š',
  u: 'ü',
  y: 'ý',
  A: 'À',
  C: 'Ç',
  E: 'É',
  I: 'Î',
  N: 'Ñ',
  O: 'Ö',
  S: 'Š',
  U: 'Ü',
  Y: 'Ý',
};

/** Lengthens and accents the words of plain text. */
export function stretchText(text: string): string {
  return text.replace(/\p{L}+/gu, (word) => {
    const longer = word + word.slice(0, Math.ceil(word.length / 2)).toLowerCase();
    return Array.from(longer, (letter) => ACCENTS[letter] ?? letter).join('');
  });
}

function stretchElements(elements: MessageFormatElement[]): MessageFormatElement[] {
  return elements.map((element) => {
    if (isLiteralElement(element)) return { ...element, value: stretchText(element.value) };
    if (isTagElement(element)) return { ...element, children: stretchElements(element.children) };
    if (isPluralElement(element) || isSelectElement(element)) {
      const options = Object.fromEntries(
        Object.entries(element.options).map(([key, option]) => [
          key,
          { ...option, value: stretchElements(option.value) },
        ]),
      );
      return { ...element, options };
    }
    return element;
  });
}

/** Characters of the message's own text: literals, and the longest choice of a plural or select. */
function textLength(elements: MessageFormatElement[]): number {
  let length = 0;
  for (const element of elements) {
    if (isLiteralElement(element)) length += element.value.length;
    else if (isTagElement(element)) length += textLength(element.children);
    else if (isPluralElement(element) || isSelectElement(element)) {
      length += Math.max(
        ...Object.values(element.options).map((option) => textLength(option.value)),
      );
    }
  }
  return length;
}

/**
 * One message, stretched and bracketed. Numbers and punctuation do not grow, so
 * a message that is mostly figures gets a filler word to reach 40% longer.
 */
export function stretchMessage(message: string): MessageFormatElement[] {
  const original = parse(message);
  const stretched = stretchElements(original);
  const shortBy = Math.ceil(textLength(original) * 1.4) + 1 - (textLength(stretched) + 2);
  const filler = shortBy > 0 ? ` ${'ẋ'.repeat(Math.max(shortBy - 1, 1))}` : '';
  return [
    { type: TYPE.literal, value: '[' },
    ...stretched,
    { type: TYPE.literal, value: `${filler}]` },
  ];
}

/** A whole catalogue, already parsed. */
export function stretchCatalogue(
  catalogue: Record<string, string>,
): Record<string, MessageFormatElement[]> {
  return Object.fromEntries(
    Object.entries(catalogue).map(([id, message]) => [id, stretchMessage(message)]),
  );
}
