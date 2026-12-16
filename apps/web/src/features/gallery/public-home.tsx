import type { ReactNode } from 'react';

import { t } from '../../shared/i18n';
import { td } from '../../shared/i18n/developer';
import { EventCard, FeatureGrid, Hero } from '../../shared/layout/public-sections';
import { Main } from '../../shared/page';
import { CalendarDays, ChartColumn, ScanLine, Ticket, Users } from '../../shared/ui/icons';
import { StatusBadge } from '../../shared/ui/status-badge';
import { publicBase } from './preview-menus';

const features = [
  {
    icon: CalendarDays,
    title: td('previews.feature.create'),
    text: td('previews.feature.createText'),
  },
  { icon: Ticket, title: td('previews.feature.tickets'), text: td('previews.feature.ticketsText') },
  { icon: Users, title: td('previews.feature.people'), text: td('previews.feature.peopleText') },
  { icon: ScanLine, title: td('previews.feature.entry'), text: td('previews.feature.entryText') },
  {
    icon: ChartColumn,
    title: td('previews.feature.operations'),
    text: td('previews.feature.operationsText'),
  },
];

/** The homepage as proposed (P003 §11). Features are planned and events are samples. */
export function PublicHome(): ReactNode {
  const to = `${publicBase}/discover`;
  return (
    <Main title={t('page.title', { page: td('previews.publicTitle'), product: t('product') })}>
      <div className="public-page">
        <Hero eyebrow={td('previews.publicEyebrow')} title={td('previews.hero.title')}>
          <p>{td('previews.hero.text')}</p>
        </Hero>

        <section className="grid w-full gap-4" aria-labelledby="home-features">
          <h2 id="home-features">{td('previews.features')}</h2>
          <p className="measure text-text-muted">{td('previews.featuresNotice')}</p>
          <FeatureGrid items={features} />
        </section>

        <section className="grid w-full gap-4" aria-labelledby="home-events">
          <h2 id="home-events">{td('previews.sampleEvents')}</h2>
          <p className="measure text-text-muted">{td('previews.sampleEventsNotice')}</p>
          <ul className="card-grid">
            <EventCard
              event={{
                to,
                title: td('previews.event.one'),
                start: '2027-03-12T18:30:00Z',
                timeZone: 'America/New_York',
                place: td('previews.event.onePlace'),
                from: { minor: 2500, currency: 'USD' },
              }}
            />
            <EventCard
              event={{
                to,
                title: td('previews.event.two'),
                start: '2027-04-02T23:30:00Z',
                timeZone: 'Asia/Tokyo',
                place: td('previews.event.twoPlace'),
                from: { minor: 0, currency: 'JPY' },
              }}
            />
            <EventCard
              event={{
                to,
                title: td('previews.event.three'),
                start: '2027-05-20T08:00:00Z',
                timeZone: 'Europe/Lisbon',
                place: td('previews.event.threePlace'),
                status: <StatusBadge tone="neutral">{td('previews.event.soldOut')}</StatusBadge>,
              }}
            />
          </ul>
        </section>
      </div>
    </Main>
  );
}
