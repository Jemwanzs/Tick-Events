/**
 * The person's language and region for formatting numbers, money and dates,
 * from the browser. P02-M8 replaces this with the translation setup. No region
 * is assumed: without one, Intl uses the language's general conventions.
 */
export function userLocale(): string {
  return navigator.languages[0] ?? navigator.language;
}
