import type { ReactNode } from 'react';
import { Link } from 'react-router';

import { formatMoney } from '../forms/money';
import { currentLocale, t } from '../i18n';
import { Figure } from '../ui/figure';
import { CalendarDays, type Icon } from '../ui/icons';

/** The top of a public page: one message, and the next step if it exists. */
export function Hero({
  eyebrow,
  title,
  children,
  actions,
}: {
  eyebrow?: string;
  title: string;
  children: ReactNode;
  actions?: ReactNode;
}): ReactNode {
  return (
    <div className="hero">
      {eyebrow && <p className="eyebrow">{eyebrow}</p>}
      <h1>{title}</h1>
      <span className="brand-band hero-band" aria-hidden="true" />
      <div className="lead">{children}</div>
      {actions && <div className="hero-actions">{actions}</div>}
    </div>
  );
}

/** What the product does. Describe only what exists, or label it as planned. */
export function FeatureGrid({
  items,
}: {
  items: readonly { title: string; text: string; icon: Icon }[];
}): ReactNode {
  return (
    <ul className="card-grid">
      {items.map(({ title, text, icon: FeatureIcon }) => (
        <li key={title} className="card">
          <FeatureIcon className="feature-icon" />
          <h3>{title}</h3>
          <p>{text}</p>
        </li>
      ))}
    </ul>
  );
}

export interface EventSummary {
  to: string;
  title: string;
  /** UTC instant. */
  start: string;
  /** The event's IANA time zone: people read the time at the venue. */
  timeZone: string;
  place: string;
  /** Lowest price in minor units; zero is free. Absent when not on sale. */
  from?: { minor: number; currency: string };
  /** Such as "Sold out", as a StatusBadge. */
  status?: ReactNode;
  /** The event's cover picture. Decorative here: the title names the event. */
  image?: string;
}

/** One event in a discovery list. The title is the link; the whole card is its target. */
export function EventCard({ event }: { event: EventSummary }): ReactNode {
  const locale = currentLocale();
  const date = new Intl.DateTimeFormat(locale, {
    weekday: 'short',
    day: 'numeric',
    month: 'short',
    year: 'numeric',
    hour: 'numeric',
    minute: '2-digit',
    timeZone: event.timeZone,
    timeZoneName: 'short',
  });
  return (
    <li className="card event-card">
      <div className="event-card-picture">
        {event.image ? <img src={event.image} alt="" loading="lazy" /> : <CalendarDays />}
      </div>
      <h3>
        <Link to={event.to} className="event-card-link">
          {event.title}
        </Link>
      </h3>
      <p>
        <time dateTime={event.start}>{date.format(new Date(event.start))}</time>
      </p>
      <p className="muted">{event.place}</p>
      {event.from && (
        <p>
          <Figure
            value={
              event.from.minor === 0
                ? t('events.free')
                : t('events.from', {
                    price: formatMoney(event.from.minor, event.from.currency, locale),
                  })
            }
          />
        </p>
      )}
      {event.status}
    </li>
  );
}
