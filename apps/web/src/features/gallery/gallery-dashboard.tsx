import type { ReactNode } from 'react';

import { formatMoney } from '../../shared/forms/money';
import { currentLocale } from '../../shared/i18n';
import { td } from '../../shared/i18n/developer';
import { BarChart, ChartContainer } from '../../shared/ui/chart';
import { DescriptionList } from '../../shared/ui/description-list';
import { MetricCard, MetricGrid } from '../../shared/ui/metric';
import { Tabs } from '../../shared/ui/tabs';

const sold = [
  { label: td('gallery.ticketStandard'), value: 412 },
  { label: td('gallery.ticketEarly'), value: 250 },
  { label: td('gallery.ticketGroup'), value: 96 },
  { label: td('gallery.ticketGuest'), value: 0 },
];

/** Dashboard and record components. Every figure is a labelled sample. */
export function GalleryDashboard(): ReactNode {
  const locale = currentLocale();
  const count = new Intl.NumberFormat(locale);
  const bars = sold.map((row) => ({ ...row, text: count.format(row.value) }));
  const columns = [td('gallery.ticketType'), td('gallery.ticketsSold')];

  return (
    <>
      <section className="grid w-full gap-4" aria-labelledby="gallery-dashboard">
        <h2 id="gallery-dashboard">{td('gallery.dashboard')}</h2>
        <p className="measure text-text-muted">{td('gallery.dashboardNotice')}</p>
        <MetricGrid label={td('gallery.sampleFigures')}>
          <MetricCard
            title={td('gallery.ticketsSold')}
            value={count.format(758)}
            detail={td('gallery.ofCapacity')}
            trend={{ direction: 'up', text: td('gallery.trendUp'), tone: 'good' }}
          />
          <MetricCard
            title={td('gallery.refunds')}
            value={count.format(9)}
            trend={{ direction: 'up', text: td('gallery.trendRefunds'), tone: 'bad' }}
          />
          <MetricCard
            title={td('gallery.salesValue')}
            value={formatMoney(9007199254740991, 'KWD', locale)}
            trend={{ direction: 'flat', text: td('gallery.trendFlat') }}
            explanation={td('gallery.salesValueMeaning')}
          />
          <MetricCard title={td('gallery.checkedIn')} value={td('gallery.notStarted')} />
        </MetricGrid>
        <ChartContainer
          title={td('gallery.chartTitle')}
          summary={td('gallery.chartSummary')}
          table={{ columns, rows: bars.map((bar) => [bar.label, bar.text]) }}
        >
          <BarChart bars={bars} />
        </ChartContainer>
        <div className="grid gap-4 sm:grid-cols-2">
          <ChartContainer
            title={td('gallery.chartLoading')}
            summary=""
            table={{ columns, rows: [] }}
            state="loading"
          />
          <ChartContainer
            title={td('gallery.chartEmpty')}
            summary=""
            table={{ columns, rows: [] }}
            state="empty"
          />
        </div>
      </section>

      <section className="grid w-full gap-4" aria-labelledby="gallery-record">
        <h2 id="gallery-record">{td('gallery.record')}</h2>
        <Tabs
          label={td('gallery.recordSections')}
          items={[
            {
              id: 'details',
              label: td('gallery.tabDetails'),
              content: (
                <DescriptionList
                  items={[
                    { label: td('gallery.venue'), value: 'Harbour Hall' },
                    { label: td('gallery.city'), value: undefined },
                    {
                      label: td('gallery.contactEmail'),
                      value: 'a.very.long.sample.address.for.wrapping@subdomain.example.com',
                    },
                  ]}
                />
              ),
            },
            {
              id: 'notes',
              label: td('gallery.tabNotes'),
              content: <p>{td('gallery.tabNotesText')}</p>,
            },
            {
              id: 'activity',
              label: td('gallery.tabActivity'),
              content: <p>{td('gallery.tabActivityText')}</p>,
            },
          ]}
        />
      </section>
    </>
  );
}
