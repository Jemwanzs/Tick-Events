import * as v from 'valibot';

import { currentLocale, t } from '../i18n';
import { resolveEventTime, type EventTime } from './event-time';
import type { Option, TimedChoice } from './fields';
import { parseMoney } from './money';
import { parsePhone } from './phone';

/**
 * Schema pieces for the composite fields. Each takes the typed value and gives
 * the stored one, with a message that says how to put a mistake right.
 */

/**
 * A field label inside a sentence: "Enter the ticket price". Right for English;
 * a language that capitalises nouns needs another rule (GAP-027).
 */
function inSentence(label: string): string {
  return label.toLocaleLowerCase(currentLocale());
}

/** Text to whole minor units. Messages name the field, for the error summary. */
export function moneyAmount(currency: string, locale: string, label: string) {
  return v.pipe(
    v.string(),
    v.rawTransform<string, number>(({ dataset, addIssue, NEVER }) => {
      const parsed = parseMoney(dataset.value, currency, locale);
      if (parsed.ok) return parsed.minor;
      addIssue({
        message: t(`forms.problems.money.${parsed.problem}`, {
          label: inSentence(label),
          currency,
        }),
      });
      return NEVER;
    }),
  );
}

/** Country and number to E.164. */
export function phoneNumber(label: string) {
  return v.pipe(
    v.object({ country: v.string(), number: v.string() }),
    v.rawTransform<{ country: string; number: string }, string>(({ dataset, addIssue, NEVER }) => {
      const parsed = parsePhone(dataset.value.number, dataset.value.country);
      if (parsed.ok) return parsed.e164;
      addIssue({
        message: t(`forms.problems.phone.${parsed.problem}`, { label: inSentence(label) }),
      });
      return NEVER;
    }),
  );
}

/** Date, time and zone to an EventTime with its UTC instant. */
export function eventTime(label: string) {
  return v.pipe(
    v.object({ date: v.string(), time: v.string(), timeZone: v.string() }),
    v.rawTransform<{ date: string; time: string; timeZone: string }, EventTime>(
      ({ dataset, addIssue, NEVER }) => {
        const { date, time, timeZone } = dataset.value;
        const resolved = resolveEventTime(date, time, timeZone);
        if (resolved.ok) return resolved.value;
        addIssue({
          message: t(`forms.problems.time.${resolved.problem}`, {
            label: inSentence(label),
            zone: timeZone,
          }),
        });
        return NEVER;
      },
    ),
  );
}

/** What a TimedChoicesField gives: the choices made, each with its end or none. */
export interface Chosen {
  value: string;
  /** RFC 3339 in UTC, or null for no end. */
  until: string | null;
}

/**
 * The choices of a TimedChoicesField, in the order of options. An end needs both a
 * date and a time, must exist in the zone, and must be later than now.
 */
export function timedChoices(options: readonly Option[], timeZone: string, now = () => new Date()) {
  return v.pipe(
    v.array(v.object({ on: v.boolean(), date: v.string(), time: v.string() })),
    v.rawTransform<TimedChoice[], Chosen[]>(({ dataset, addIssue, NEVER }) => {
      const chosen: Chosen[] = [];
      for (const [index, { on, date, time }] of dataset.value.entries()) {
        const option = options[index];
        if (!on || !option) continue;
        if (date === '' && time === '') {
          chosen.push({ value: option.value, until: null });
          continue;
        }
        const choice = option.label;
        if (date === '' || time === '') {
          addIssue({ message: t('forms.problems.end.incomplete', { choice }) });
          return NEVER;
        }
        const resolved = resolveEventTime(date, time, timeZone);
        if (!resolved.ok) {
          const label = t('forms.timedChoice.endOf', { choice });
          addIssue({
            message: t(`forms.problems.time.${resolved.problem}`, { label, zone: timeZone }),
          });
          return NEVER;
        }
        if (new Date(resolved.value.instant) <= now()) {
          addIssue({ message: t('forms.problems.end.past', { choice }) });
          return NEVER;
        }
        chosen.push({ value: option.value, until: resolved.value.instant });
      }
      return chosen;
    }),
  );
}

/** Text that may be left out, trimmed. */
export function optionalText(maxLength = 200) {
  return v.pipe(
    v.string(),
    v.trim(),
    v.maxLength(maxLength, t('forms.problems.tooLong', { max: maxLength })),
  );
}

/** Required text, trimmed. */
export function requiredText(message: string, maxLength = 200) {
  return v.pipe(optionalText(maxLength), v.nonEmpty(message));
}
