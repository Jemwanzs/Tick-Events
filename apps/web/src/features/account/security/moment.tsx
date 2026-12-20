import type { ReactNode } from 'react';

import { isTimeZone } from '../../../shared/forms/event-time';
import { currentLocale } from '../../../shared/i18n';
import { useAccount } from '../account-area';

/** Writes instants in the time zone of the person's profile, or else of the device. */
export function useMoments(): (instant: string) => string {
  const { timeZone } = useAccount().details;
  const format = new Intl.DateTimeFormat(currentLocale(), {
    dateStyle: 'medium',
    timeStyle: 'short',
    ...(timeZone && isTimeZone(timeZone) ? { timeZone } : {}),
  });
  return (instant) => format.format(new Date(instant));
}

export function Moment({ at }: { at: string }): ReactNode {
  const moments = useMoments();
  return <time dateTime={at}>{moments(at)}</time>;
}
