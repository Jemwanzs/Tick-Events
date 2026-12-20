import {
  CalendarDateTime,
  parseAbsolute,
  parseDateTime,
  toCalendarDateTime,
  toZoned,
} from '@internationalized/date';

/**
 * A local date and time in a named timezone, with the instant it means. The
 * organizer's own wording is kept, so the instant can be recalculated if a
 * government changes its clock rules before the event (GLOBALIZATION).
 */
export interface EventTime {
  /** As entered: YYYY-MM-DDTHH:mm, no offset. */
  local: string;
  /** IANA name, for example Europe/London. */
  timeZone: string;
  /** RFC 3339 in UTC, for example 2027-03-28T00:30:00Z. */
  instant: string;
}

/**
 * skipped: the clocks jump past this time on that day, so it never happens.
 * repeated: the clocks go back and this time happens twice. Neither is guessed;
 * the person chooses another time (D-123, Proposed).
 */
export type EventTimeProblem = 'empty' | 'invalid' | 'unknownZone' | 'skipped' | 'repeated';

export type ResolvedEventTime =
  { ok: true; value: EventTime } | { ok: false; problem: EventTimeProblem };

export function isTimeZone(name: string): boolean {
  try {
    new Intl.DateTimeFormat('en', { timeZone: name });
    return true;
  } catch {
    return false;
  }
}

/** Every IANA zone the browser knows, plus UTC, which some browsers leave out. */
export function timeZones(): string[] {
  const zones = Intl.supportedValuesOf('timeZone');
  return zones.includes('UTC') ? zones : [...zones, 'UTC'];
}

/** An instant as the date and time inputs of that zone show it: YYYY-MM-DD and HH:mm. */
export function localDateTime(instant: string, timeZone: string): { date: string; time: string } {
  const local = toCalendarDateTime(parseAbsolute(instant, timeZone)).toString();
  return { date: local.slice(0, 10), time: local.slice(11, 16) };
}

/** date is YYYY-MM-DD and time is HH:mm, as native date and time inputs give them. */
export function resolveEventTime(date: string, time: string, timeZone: string): ResolvedEventTime {
  if (date === '' || time === '' || timeZone === '') return { ok: false, problem: 'empty' };
  if (!isTimeZone(timeZone)) return { ok: false, problem: 'unknownZone' };

  let local: CalendarDateTime;
  try {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(date) || !/^\d{2}:\d{2}$/.test(time)) throw new Error();
    local = parseDateTime(`${date}T${time}`);
  } catch {
    return { ok: false, problem: 'invalid' };
  }

  const earlier = toZoned(local, timeZone, 'earlier');
  const later = toZoned(local, timeZone, 'later');
  if (earlier.compare(later) !== 0) {
    // In a gap neither answer shows the time that was entered.
    const shown = toCalendarDateTime(earlier);
    return { ok: false, problem: shown.compare(local) === 0 ? 'repeated' : 'skipped' };
  }

  const instant = earlier.toDate().toISOString().replace('.000Z', 'Z');
  return { ok: true, value: { local: `${date}T${time}`, timeZone, instant } };
}

/** Shows an event time in its own zone with the zone named, as the display rule says. */
export function formatEventTime(value: EventTime, locale: string): string {
  return (
    new Intl.DateTimeFormat(locale, {
      dateStyle: 'full',
      timeStyle: 'short',
      timeZone: value.timeZone,
    }).format(new Date(value.instant)) + ` (${zoneLabel(value, locale)})`
  );
}

function zoneLabel(value: EventTime, locale: string): string {
  const parts = new Intl.DateTimeFormat(locale, {
    timeZone: value.timeZone,
    timeZoneName: 'shortOffset',
  }).formatToParts(new Date(value.instant));
  const offset = parts.find((part) => part.type === 'timeZoneName')?.value ?? '';
  return `${value.timeZone}, ${offset}`;
}
