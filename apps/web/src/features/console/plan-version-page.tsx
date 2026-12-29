import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useNavigate, useParams } from 'react-router';

import { ApiError, apiAsk, apiSend } from '../../shared/api/client';
import { formatMoney } from '../../shared/forms/money';
import { formatPercent } from '../../shared/forms/percent';
import { currentLocale } from '../../shared/i18n';
import { knownText, tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { Dialog } from '../../shared/ui/dialog';
import { Receipt } from '../../shared/ui/icons';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import {
  billingName,
  NothingChargedYet,
  planProblem,
  PLANS_CREATE,
  PLANS_PUBLISH,
  PLANS_READ,
  VersionState,
} from './plans-page';
import { QuoteSection } from './quote-section';
import { planVersionQuery, type PlanCatalogue, type PlanTerms, type PlanVersion } from './queries';
import { ConsoleUnread } from './refusal';
import { ReasonInput } from './register-form';
import { useChange } from './use-change';
import { useConsole } from './use-console';
import { currencyName, regionName } from './words';

/** A plan's own page. */
export function planPath(plan: string): string {
  return `${consoleBase}/plans/${plan}`;
}

/** A version's own page; its draft is edited at `/edit` below it. */
export function versionPath(plan: string, version: string): string {
  return `${planPath(plan)}/versions/${version}`;
}

/** What an entitlement key is called, from the catalogue's keys. */
export function entitlementName(key: string): string {
  return knownText(`console.plan.entitlement.${key}`) ?? key;
}

/** Reads the version a page is about, or the page to show instead of it. */
export function useVersion(
  title: string,
): { version: PlanVersion; page?: undefined } | { version?: undefined; page: ReactNode } {
  const { may, person } = useConsole();
  const { id = '', version: versionId = '' } = useParams();
  const allowed = may(PLANS_READ);
  const { data, error, refetch } = useQuery({
    ...planVersionQuery(person, id, versionId),
    enabled: allowed,
  });
  if (data && allowed) return { version: data };
  if (allowed && error instanceof ApiError && error.status === 404) {
    return { page: <NotFoundPage /> };
  }
  return {
    page: (
      <ConsolePage title={title}>
        {allowed ? (
          <ConsoleUnread
            error={error}
            onRetry={() => {
              void refetch();
            }}
          />
        ) : (
          <NotAllowed />
        )}
      </ConsolePage>
    ),
  };
}

/** One version of a plan, with every term, and what may be done with it. */
export function PlanVersionPage(): ReactNode {
  const { version, page } = useVersion(tc('console.menu.plans'));
  if (!version) return page;
  const { terms } = version;
  return (
    <ConsolePage
      title={tc('console.plan.versionTitle', { name: terms.name, number: version.number })}
      actions={<Actions version={version} />}
    >
      <p>
        <TextLink to={planPath(version.planId)}>
          {tc('console.plan.back', { reference: version.reference })}
        </TextLink>
      </p>
      <NothingChargedYet />
      {version.requestId && (
        <InlineAlert tone="info" title={tc('console.plan.requestOpen')}>
          <TextLink to={`${consoleBase}/approvals/${version.requestId}`}>
            {tc('console.tenant.requestOpenLink')}
          </TextLink>
        </InlineAlert>
      )}
      {version.state === 'draft' && (
        <InlineAlert tone="warning" title={tc('console.plan.draftHint')} />
      )}
      <section className="stack" aria-labelledby="plan-terms">
        <h2 id="plan-terms">{tc('console.plan.terms')}</h2>
        <Facts version={version} />
      </section>
      <section className="stack" aria-labelledby="plan-prices">
        <h2 id="plan-prices">{tc('console.plan.prices')}</h2>
        <Prices terms={terms} />
      </section>
      <section className="stack" aria-labelledby="plan-entitlements">
        <h2 id="plan-entitlements">{tc('console.plan.entitlements')}</h2>
        <Entitlements terms={terms} catalogue={version.catalogue} />
      </section>
      <QuoteSection version={version} />
    </ConsolePage>
  );
}

function Facts({ version }: { version: PlanVersion }): ReactNode {
  const { terms } = version;
  return (
    <DescriptionList
      items={[
        { label: tc('console.registers.status'), value: <VersionState state={version.state} /> },
        { label: tc('console.plans.name'), value: terms.name },
        { label: tc('console.plans.reference'), value: <code>{version.reference}</code> },
        { label: tc('console.plan.description'), value: terms.description },
        { label: tc('console.plans.billing'), value: billingName(terms.billing) },
        {
          label: tc('console.plan.trialDays'),
          value: tc('console.unit.days', { count: terms.trialDays }),
        },
        {
          label: tc('console.plan.graceDays'),
          value: tc('console.unit.days', { count: terms.graceDays }),
        },
        {
          label: tc('console.plan.markets'),
          value:
            terms.markets.length > 0
              ? terms.markets.map(regionName).join(', ')
              : tc('console.plan.noMarkets'),
        },
        { label: tc('console.plan.note'), value: terms.note },
        {
          label: tc('console.plan.effectiveFrom'),
          value: version.effectiveFrom ? <Moment at={version.effectiveFrom} /> : undefined,
        },
        ...(version.retiredAt
          ? [{ label: tc('console.plan.retiredAt'), value: <Moment at={version.retiredAt} /> }]
          : []),
        {
          label: tc('console.markets.updated'),
          value: <Moment at={version.updatedAt} />,
        },
      ]}
    />
  );
}

/** Each price as its own facts, so phones show every amount as well. */
function Prices({ terms }: { terms: PlanTerms }): ReactNode {
  const locale = currentLocale();
  if (terms.prices.length === 0) {
    return (
      <EmptyState
        icon={Receipt}
        title={tc(
          terms.billing === 'contract' ? 'console.plan.contractPrices' : 'console.plan.noPrices',
        )}
      />
    );
  }
  return (
    <ul className="stack">
      {terms.prices.map(({ currency, baseAmount, feeBasisPoints, ticketFeeAmount }) => (
        <li key={currency} className="stack">
          <h3>
            {tc('console.currencies.named', { code: currency, name: currencyName(currency) })}
          </h3>
          <DescriptionList
            items={[
              {
                label: tc('console.plan.baseAmount'),
                value: formatMoney(baseAmount, currency, locale),
              },
              {
                label: tc('console.plan.feeRate'),
                value: formatPercent(feeBasisPoints, locale),
              },
              {
                label: tc('console.plan.ticketFee'),
                value: formatMoney(ticketFeeAmount, currency, locale),
              },
            ]}
          />
        </li>
      ))}
    </ul>
  );
}

/** What an included entitlement allows, in words. */
function allowance(kind: string, quantity: number | null | undefined): string {
  if (kind !== 'limit') return tc('console.plan.included');
  return quantity === null || quantity === undefined
    ? tc('console.plan.noLimit')
    : tc('console.plan.upTo', { count: quantity });
}

function Entitlements({
  terms,
  catalogue,
}: {
  terms: PlanTerms;
  catalogue: PlanCatalogue;
}): ReactNode {
  const given = new Map(terms.entitlements.map((one) => [one.key, one]));
  return (
    <DescriptionList
      items={catalogue.entitlements.map(({ key, kind }) => {
        const one = given.get(key);
        return {
          label: entitlementName(key),
          value: one?.included ? allowance(kind, one.quantity) : tc('console.plan.notIncluded'),
        };
      })}
    />
  );
}

type Move = 'publish' | 'retire' | 'archive';

function Actions({ version }: { version: PlanVersion }): ReactNode {
  const { may } = useConsole();
  const [open, setOpen] = useState<Move>();
  const titles: Record<Move, string> = {
    publish: tc('console.plan.askToPublish'),
    retire: tc('console.plan.retire'),
    archive: tc('console.plan.archive'),
  };
  const moves: Move[] = [];
  const editable = version.state === 'draft' && !version.requestId;
  if (editable && may(PLANS_PUBLISH)) moves.push('publish');
  if (version.state === 'published' && may(PLANS_PUBLISH)) moves.push('retire');
  if (version.state === 'retired' && may(PLANS_PUBLISH)) moves.push('archive');
  const edit = editable && may(PLANS_CREATE);
  if (!edit && moves.length === 0) return null;
  return (
    <div className="cluster">
      {edit && (
        <ButtonLink to={`${versionPath(version.planId, version.id)}/edit`} variant="secondary">
          {tc('console.plan.editDraft')}
        </ButtonLink>
      )}
      {moves.map((move) => (
        <Button
          key={move}
          variant={move === 'publish' ? 'primary' : 'secondary'}
          onClick={() => {
            setOpen(move);
          }}
        >
          {titles[move]}
        </Button>
      ))}
      <Dialog
        title={open ? titles[open] : ''}
        isOpen={open !== undefined}
        onOpenChange={(isOpen) => {
          if (!isOpen) setOpen(undefined);
        }}
      >
        {(close) => open && <MoveForm version={version} move={open} onDone={close} />}
      </Dialog>
    </div>
  );
}

function MoveForm({
  version,
  move,
  onDone,
}: {
  version: PlanVersion;
  move: Move;
  onDone: () => void;
}): ReactNode {
  const navigate = useNavigate();
  const { run, isBusy, problem, identity } = useChange();
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  const name = version.terms.name;
  const number = version.number;
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        if (!reason.trim()) {
          setFault(tc('console.change.problems.reason'));
          return;
        }
        setFault(undefined);
        void run(
          async () => {
            try {
              if (move === 'publish') {
                const answer = await apiAsk(
                  'post',
                  [
                    '/api/v1/staff/plans/{id}/versions/{version}/publish',
                    version.planId,
                    version.id,
                  ],
                  (body) => typeof body.outcome === 'string',
                  { revision: version.revision, reason: reason.trim() },
                );
                return answer.requestId ?? '';
              }
              await apiSend(
                'post',
                move === 'retire'
                  ? [
                      '/api/v1/staff/plans/{id}/versions/{version}/retire',
                      version.planId,
                      version.id,
                    ]
                  : [
                      '/api/v1/staff/plans/{id}/versions/{version}/archive',
                      version.planId,
                      version.id,
                    ],
                { reason: reason.trim() },
              );
              return '';
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                setFault(
                  refused.fields
                    .map(({ field, code }) => planProblem(field, code))
                    .filter((text, index, all) => all.indexOf(text) === index)
                    .join(' '),
                );
                return false;
              }
              throw refused;
            }
          },
          () => tc(`console.plan.${move}Done`, { name, number }),
        ).then((request) => {
          if (request === undefined || request === false) return;
          onDone();
          if (request) void navigate(`${consoleBase}/approvals/${request}`);
        });
      }}
    >
      <p>{tc(`console.plan.${move}Lead`, { name, number })}</p>
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <ReasonInput id={`plan-${move}-reason`} value={reason} onChange={setReason} />
      <div>
        <Button
          type="submit"
          variant={move === 'publish' ? 'primary' : 'danger'}
          isPending={isBusy}
          pendingLabel={tc('console.change.saving')}
        >
          {tc(`console.plan.${move}Submit`)}
        </Button>
      </div>
      {identity}
    </form>
  );
}
