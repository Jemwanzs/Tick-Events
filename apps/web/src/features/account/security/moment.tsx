import type { ReactNode } from 'react';

import { isTimeZone } from '../../../shared/forms/event-time';
import { currentLocale } from '../../../shared/i18n';
import { useAccount } from '../use-account';

/** The time zone of the person's profile, or else of the device. */
export function useOwnTimeZone(): string {
  const { timeZone } = useAccount().details;
  return timeZone && isTimeZone(timeZone)
    ? timeZone
    : new Intl.DateTimeFormat().resolvedOptions().timeZone;
}

/** Writes instants in the person's own time zone. */
export function useMoments(): (instant: string) => string {
  const timeZone = useOwnTimeZone();
  const format = new Intl.DateTimeFormat(currentLocale(), {
    dateStyle: 'medium',
    timeStyle: 'short',
    timeZone,
  });
  return (instant) => format.format(new Date(instant));
}

export function Moment({ at }: { at: string }): ReactNode {
  const moments = useMoments();
  return <time dateTime={at}>{moments(at)}</time>;
}
