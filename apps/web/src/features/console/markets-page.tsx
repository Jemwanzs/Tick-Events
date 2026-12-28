import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';

import { knownText, tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Globe } from '../../shared/ui/icons';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { StatusBadge, type StatusTone } from '../../shared/ui/status-badge';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { marketsQuery, type MarketEntry } from './queries';
import { ConsoleUnread } from './refusal';
import { useConsole } from './use-console';
import { regionName } from './words';

/** Reading and changing the registers of markets, currencies and languages (D-294). */
export const MARKETS_PERMISSION = 'platform.markets.manage';
/** Opening a market further, which also waits for a second person. */
export const ACTIVATE_PERMISSION = 'platform.markets.activate';

const tones: Partial<Record<string, StatusTone>> = {
  internal_testing: 'info',
  pilot: 'info',
  active: 'success',
  restricted: 'warning',
  suspended: 'error',
};

/** A market's state in words. A newer API may know one this page does not. */
export function MarketState({ status }: { status: string }): ReactNode {
  return <StatusBadge tone={tones[status] ?? 'neutral'}>{marketStateName(status)}</StatusBadge>;
}

export function marketStateName(status: string): string {
  return knownText(`console.market.state.${status}`) ?? tc('console.market.state.other');
}

/** A country's name in the person's language, or its code where the browser has none. */
export const countryName = regionName;

/** Says plainly that markets limit nothing yet (D-294), so the register is not mistaken for a switch. */
export function NothingLimitedYet(): ReactNode {
  return (
    <InlineAlert tone="info" title={tc('console.markets.notYet')}>
      {tc('console.markets.notYetHint')}
    </InlineAlert>
  );
}

function switches(market: MarketEntry): string {
  const on = [
    market.organizerRegistration && tc('console.market.organizerRegistration'),
    market.eventPublishing && tc('console.market.eventPublishing'),
    market.paidEvents && tc('console.market.paidEvents'),
  ].filter((text): text is string => typeof text === 'string');
  return on.length > 0 ? on.join(', ') : tc('console.market.nothingOn');
}

const columns: readonly Column<MarketEntry>[] = [
  {
    id: 'country',
    header: tc('console.markets.country'),
    role: 'identifier',
    cell: (market) => (
      <TextLink to={`${consoleBase}/markets/${market.id}`}>
        {tc('console.markets.countryNamed', {
          name: countryName(market.country),
          code: market.country,
        })}
      </TextLink>
    ),
  },
  {
    id: 'state',
    header: tc('console.markets.state'),
    role: 'status',
    cell: ({ status }) => <MarketState status={status} />,
  },
  {
    id: 'open',
    header: tc('console.markets.open'),
    role: 'value',
    cell: switches,
  },
  {
    id: 'currency',
    header: tc('console.market.defaultCurrency'),
    cell: ({ settings }) => settings.defaultCurrency,
  },
  {
    id: 'updated',
    header: tc('console.markets.updated'),
    cell: ({ updatedAt }) => <Moment at={updatedAt} />,
  },
];

/** Every country Tick'Events has been prepared for, and how far each is open (P005 §21). */
export function MarketsPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage
      title={tc('console.menu.markets')}
      lead={tc('console.markets.lead')}
      actions={
        may(MARKETS_PERMISSION) && (
          <ButtonLink to={`${consoleBase}/markets/new`}>
            {tc('console.marketForm.create')}
          </ButtonLink>
        )
      }
    >
      {may(MARKETS_PERMISSION) ? <Register /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Register(): ReactNode {
  const { person } = useConsole();
  const { data, error, refetch } = useQuery(marketsQuery(person));
  return (
    <>
      <NothingLimitedYet />
      <DataRegister
        label={tc('console.markets.register')}
        rows={data?.items ?? []}
        rowKey={({ id }) => id}
        rowLabel={({ country }) => countryName(country)}
        columns={columns}
        error={
          !data && (
            <ConsoleUnread
              error={error}
              onRetry={() => {
                void refetch();
              }}
            />
          )
        }
        empty={<EmptyState icon={Globe} title={tc('console.markets.none')} />}
      />
    </>
  );
}
