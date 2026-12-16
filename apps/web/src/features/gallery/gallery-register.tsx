import { useMemo, useState, type ReactNode } from 'react';

import { formatMoney } from '../../shared/forms/money';
import { currentLocale, t } from '../../shared/i18n';
import { td } from '../../shared/i18n/developer';
import { DataRegister, type Column, type Sort } from '../../shared/register/data-register';
import { FilterBar } from '../../shared/register/filter-bar';
import { Pagination } from '../../shared/register/pagination';
import { Button } from '../../shared/ui/button';
import { Figure } from '../../shared/ui/figure';
import { Inbox } from '../../shared/ui/icons';
import { EmptyState } from '../../shared/ui/status';
import { StatusBadge, type StatusTone } from '../../shared/ui/status-badge';
import { showToast } from '../../shared/ui/toast';

type OrderState = 'draft' | 'awaiting_payment' | 'confirmed' | 'expired' | 'cancelled';

interface SampleOrder {
  reference: string;
  buyer: string;
  event: string;
  state: OrderState;
  amount: number;
  currency: string;
  tickets: number;
  created: string;
}

// Order states from DATA_DICTIONARY (Proposed). Tones are for this sample.
const states: Record<OrderState, { label: string; tone: StatusTone }> = {
  draft: { label: td('gallery.stateDraft'), tone: 'neutral' },
  awaiting_payment: { label: td('gallery.stateAwaiting'), tone: 'warning' },
  confirmed: { label: td('gallery.stateConfirmed'), tone: 'success' },
  expired: { label: td('gallery.stateExpired'), tone: 'neutral' },
  cancelled: { label: td('gallery.stateCancelled'), tone: 'error' },
};

// Sample rows that test the layout: a very long name, the largest amount the
// system allows, and currencies with 0, 2 and 3 decimal places.
const sample: SampleOrder[] = [
  [
    'SMP-1001',
    'Amani Wanjiru',
    'Harbour Lights',
    'confirmed',
    450000,
    'USD',
    2,
    '2027-01-04T09:12:00Z',
  ],
  [
    'SMP-1002',
    'Maximiliana Konstantinopoulou-Oyelaran Featherstonehaugh',
    'Annual Regional Developers and Product Leadership Summit',
    'awaiting_payment',
    9007199254740991,
    'KWD',
    12,
    '2027-01-05T14:40:00Z',
  ],
  ['SMP-1003', 'Li Wei', 'Harbour Lights', 'cancelled', 1500, 'EUR', 1, '2027-01-06T08:05:00Z'],
  [
    'SMP-1004',
    'Olusegun Adeyemi',
    'Night Market',
    'confirmed',
    250000,
    'UGX',
    4,
    '2027-01-06T19:30:00Z',
  ],
  ['SMP-1005', 'Sofia García', 'Night Market', 'expired', 3000, 'USD', 1, '2027-01-07T11:00:00Z'],
  ['SMP-1006', 'Noah Müller', 'Harbour Lights', 'draft', 0, 'EUR', 0, '2027-01-08T10:20:00Z'],
  [
    'SMP-1007',
    'Fatima Zahra',
    'Jazz on the Lawn',
    'confirmed',
    12500,
    'USD',
    3,
    '2027-01-09T16:45:00Z',
  ],
  [
    'SMP-1008',
    'Kofi Mensah',
    'Jazz on the Lawn',
    'awaiting_payment',
    7250,
    'KWD',
    2,
    '2027-01-10T07:15:00Z',
  ],
  ['SMP-1009', 'Aiko Tanaka', 'Night Market', 'confirmed', 98000, 'UGX', 1, '2027-01-11T13:05:00Z'],
  [
    'SMP-1010',
    'Ravi Patel',
    'Harbour Lights',
    'confirmed',
    45000,
    'USD',
    1,
    '2027-01-12T18:50:00Z',
  ],
  [
    'SMP-1011',
    'Chloé Martin',
    'Jazz on the Lawn',
    'cancelled',
    8000,
    'EUR',
    2,
    '2027-01-13T09:35:00Z',
  ],
  ['SMP-1012', 'Juma Hassan', 'Night Market', 'confirmed', 60000, 'UGX', 6, '2027-01-14T20:10:00Z'],
].map(([reference, buyer, event, state, amount, currency, tickets, created]) => ({
  reference,
  buyer,
  event,
  state,
  amount,
  currency,
  tickets,
  created,
})) as SampleOrder[];

const PAGE_SIZE = 5;

/** A register with filters, sorting and pages, over sample orders. */
export function GalleryRegister(): ReactNode {
  const locale = currentLocale();
  const [search, setSearch] = useState('');
  const [state, setState] = useState('');
  const [sort, setSort] = useState<Sort>({ column: 'reference', direction: 'ascending' });
  const [page, setPage] = useState(1);
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  // A changed filter can hide chosen rows, so the choice starts again.
  const restart = () => {
    setPage(1);
    setSelected(new Set());
  };

  const columns = useMemo<Column<SampleOrder>[]>(() => {
    const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' });
    const count = new Intl.NumberFormat(locale);
    return [
      {
        id: 'reference',
        header: td('gallery.reference'),
        role: 'identifier',
        sortable: true,
        cell: (row) => row.reference,
      },
      {
        id: 'buyer',
        header: td('gallery.buyer'),
        priority: true,
        sortable: true,
        cell: (row) => row.buyer,
      },
      { id: 'event', header: td('gallery.event'), cell: (row) => row.event },
      {
        id: 'state',
        header: td('gallery.status'),
        role: 'status',
        cell: (row) => (
          <StatusBadge tone={states[row.state].tone}>{states[row.state].label}</StatusBadge>
        ),
      },
      {
        id: 'amount',
        header: td('gallery.amount'),
        role: 'value',
        align: 'end',
        cell: (row) => <Figure value={formatMoney(row.amount, row.currency, locale)} />,
      },
      {
        id: 'tickets',
        header: td('gallery.ticketCount'),
        align: 'end',
        sortable: true,
        cell: (row) => <span className="numeric">{count.format(row.tickets)}</span>,
      },
      {
        id: 'created',
        header: td('gallery.created'),
        sortable: true,
        cell: (row) => dates.format(new Date(row.created)),
      },
    ];
  }, [locale]);

  const filtered = useMemo(() => {
    const term = search.trim().toLocaleLowerCase(locale);
    const rows = sample.filter(
      (row) =>
        (state === '' || row.state === state) &&
        (term === '' ||
          row.buyer.toLocaleLowerCase(locale).includes(term) ||
          row.reference.toLocaleLowerCase(locale).includes(term)),
    );
    // Amounts in different currencies are never compared, so they cannot be sorted.
    const key = sort.column as 'reference' | 'buyer' | 'tickets' | 'created';
    const collator = new Intl.Collator(locale, { numeric: true });
    rows.sort((one, two) => {
      const order =
        key === 'tickets' ? one.tickets - two.tickets : collator.compare(one[key], two[key]);
      return sort.direction === 'ascending' ? order : -order;
    });
    return rows;
  }, [search, state, sort, locale]);

  const pageRows = filtered.slice((page - 1) * PAGE_SIZE, page * PAGE_SIZE);
  const active = (search.trim() === '' ? 0 : 1) + (state === '' ? 0 : 1);
  const clear = () => {
    setSearch('');
    setState('');
    restart();
  };

  return (
    <section className="grid w-full gap-4" aria-labelledby="gallery-register">
      <h2 id="gallery-register">{td('gallery.registers')}</h2>
      <p className="measure text-text-muted">{td('gallery.registerNotice')}</p>

      <FilterBar activeCount={active} onClear={clear}>
        <div className="field">
          <label className="field-label" htmlFor="gallery-search">
            {td('gallery.search')}
          </label>
          <input
            id="gallery-search"
            className="input"
            type="search"
            value={search}
            onChange={(event) => {
              setSearch(event.target.value);
              restart();
            }}
          />
        </div>
        <div className="field">
          <label className="field-label" htmlFor="gallery-state">
            {td('gallery.status')}
          </label>
          <select
            id="gallery-state"
            className="select"
            value={state}
            onChange={(event) => {
              setState(event.target.value);
              restart();
            }}
          >
            <option value="">{td('gallery.anyStatus')}</option>
            {Object.entries(states).map(([value, { label }]) => (
              <option key={value} value={value}>
                {label}
              </option>
            ))}
          </select>
        </div>
      </FilterBar>

      <DataRegister
        label={td('gallery.sampleOrders')}
        rows={pageRows}
        rowKey={(row) => row.reference}
        rowLabel={(row) => row.reference}
        columns={columns}
        sort={sort}
        onSortChange={(next) => {
          setSort(next);
          setPage(1);
        }}
        selection={{
          selected,
          onChange: setSelected,
          actions: (
            <Button
              variant="secondary"
              onClick={() => {
                showToast(td('gallery.wouldExport', { count: selected.size }));
              }}
            >
              {td('gallery.exportSelected')}
            </Button>
          ),
        }}
        action={(row) => (
          <Button
            variant="secondary"
            aria-label={td('gallery.openOrder', { reference: row.reference })}
            onClick={() => {
              showToast(td('gallery.wouldOpen', { reference: row.reference }));
            }}
          >
            {td('gallery.open')}
          </Button>
        )}
        empty={
          <EmptyState
            icon={Inbox}
            title={td('gallery.noMatches')}
            action={
              <Button variant="secondary" onClick={clear}>
                {t('register.clearFilters')}
              </Button>
            }
          />
        }
      />

      {filtered.length > 0 && (
        <Pagination
          page={page}
          pageSize={PAGE_SIZE}
          total={filtered.length}
          onPageChange={setPage}
        />
      )}
    </section>
  );
}
