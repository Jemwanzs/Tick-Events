import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';

import { knownText, tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { CreditCard } from '../../shared/ui/icons';
import { TextLink } from '../../shared/ui/link';
import { StatusBadge, type StatusTone } from '../../shared/ui/status-badge';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { subscriptionsQuery, type SubscriptionRegisterEntry } from './queries';
import { ConsoleUnread } from './refusal';
import { useConsole } from './use-console';

/** Which plan each workspace is on (D-305). */
export const SUBSCRIPTIONS_MANAGE = 'platform.subscriptions.manage';

/** A workspace's plan page. */
export function workspacePlanPath(tenant: string): string {
  return `${consoleBase}/subscriptions/${tenant}`;
}

const tones: Partial<Record<string, StatusTone>> = {
  trial: 'info',
  active: 'success',
  cancelled: 'warning',
};

/** A subscription's status, in words and never by colour alone. */
export function SubscriptionState({ status }: { status: string }): ReactNode {
  return (
    <StatusBadge tone={tones[status] ?? 'neutral'}>
      {knownText(`console.subscription.state.${status}`) ?? tc('console.subscription.state.other')}
    </StatusBadge>
  );
}

/** Says plainly that a subscription records terms and charges nothing. */
export function NothingBilledYet(): ReactNode {
  return (
    <InlineAlert tone="info" title={tc('console.subscriptions.notYet')}>
      {tc('console.subscriptions.notYetHint')}
    </InlineAlert>
  );
}

export function SubscriptionsPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.menu.subscriptions')} lead={tc('console.subscriptions.lead')}>
      {may(SUBSCRIPTIONS_MANAGE) ? <Register /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Register(): ReactNode {
  const { person } = useConsole();
  const { data, error, refetch } = useQuery(subscriptionsQuery(person));
  const columns: readonly Column<SubscriptionRegisterEntry>[] = [
    {
      id: 'workspace',
      header: tc('console.subscriptions.workspace'),
      role: 'identifier',
      cell: ({ tenantId, tenantName }) => (
        <TextLink to={workspacePlanPath(tenantId)}>{tenantName}</TextLink>
      ),
    },
    {
      id: 'status',
      header: tc('console.registers.status'),
      role: 'status',
      cell: ({ inForce }) =>
        inForce ? (
          <SubscriptionState status={inForce.status} />
        ) : (
          <StatusBadge tone="neutral">{tc('console.subscriptions.noPlan')}</StatusBadge>
        ),
    },
    {
      id: 'plan',
      header: tc('console.subscriptions.plan'),
      priority: true,
      cell: ({ inForce }) =>
        inForce
          ? tc('console.subscriptions.planVersion', {
              name: inForce.planName,
              number: inForce.version,
            })
          : '–',
    },
    {
      id: 'since',
      header: tc('console.subscriptions.since'),
      cell: ({ inForce }) => (inForce ? <Moment at={inForce.startsAt} /> : '–'),
    },
    {
      id: 'until',
      header: tc('console.subscriptions.until'),
      cell: ({ inForce }) =>
        inForce?.endsAt ? (
          <Moment at={inForce.endsAt} />
        ) : inForce?.trialEndsAt ? (
          <>
            {tc('console.subscriptions.trialUntil')} <Moment at={inForce.trialEndsAt} />
          </>
        ) : (
          '–'
        ),
    },
    {
      id: 'scheduled',
      header: tc('console.subscriptions.scheduled'),
      cell: ({ scheduled }) => (scheduled ? tc('console.subscriptions.yes') : '–'),
    },
  ];
  return (
    <>
      <NothingBilledYet />
      <DataRegister
        label={tc('console.subscriptions.register')}
        rows={data?.items ?? []}
        rowKey={({ tenantId }) => tenantId}
        rowLabel={({ tenantName }) => tenantName}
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
        empty={<EmptyState icon={CreditCard} title={tc('console.subscriptions.none')} />}
      />
    </>
  );
}
