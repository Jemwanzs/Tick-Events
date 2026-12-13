import * as v from 'valibot';

import { messages } from '../messages';
import { resolveEventTime, type EventTime } from './event-time';
import { parseMoney } from './money';
import { parsePhone } from './phone';

/**
 * Schema pieces for the composite fields. Each takes the typed value and gives
 * the stored one, with a message that says how to put a mistake right.
 */

const problems = messages.forms.problems;

/** Text to whole minor units. Messages name the field, for the error summary. */
export function moneyAmount(currency: string, locale: string, label: string) {
  return v.pipe(
    v.string(),
    v.rawTransform<string, number>(({ dataset, addIssue, NEVER }) => {
      const parsed = parseMoney(dataset.value, currency, locale);
      if (parsed.ok) return parsed.minor;
      addIssue({ message: problems.money[parsed.problem](label, currency) });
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
      addIssue({ message: problems.phone[parsed.problem](label) });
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
        addIssue({ message: problems.time[resolved.problem](label, timeZone) });
        return NEVER;
      },
    ),
  );
}

/** Required text, trimmed. */
export function requiredText(message: string, maxLength = 200) {
  return v.pipe(
    v.string(),
    v.trim(),
    v.nonEmpty(message),
    v.maxLength(maxLength, messages.forms.problems.tooLong(maxLength)),
  );
}
