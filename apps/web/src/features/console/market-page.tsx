import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useParams } from 'react-router';

import { ApiError, apiSend } from '../../shared/api/client';
import { tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { Dialog } from '../../shared/ui/dialog';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { StatusBadge } from '../../shared/ui/status-badge';
import { InlineAlert } from '../../shared/ui/status';
import { Tabs } from '../../shared/ui/tabs';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { countryName, MARKETS_PERMISSION, MarketState, NothingLimitedYet } from './markets-page';
import {
  marketHistoryQuery,
  marketQuery,
  type MarketPrerequisite,
  type MarketProfile,
} from './queries';
import { RecordHistory } from './record-history';
import { ConsoleUnread } from './refusal';
import { useChange } from './use-change';
import { useConsole } from './use-console';
import { currencyName, languageName, prerequisiteName } from './words';

/** One market: its settings, its launch checklist and what was done to it (P005 §21). */
export function MarketPage(): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(MARKETS_PERMISSION);
  const { data, error, refetch } = useQuery({ ...marketQuery(person, id), enabled: allowed });
  if (!allowed) {
    return (
      <ConsolePage title={tc('console.menu.markets')}>
        <NotAllowed />
      </ConsolePage>
    );
  }
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    return (
      <ConsolePage title={tc('console.menu.markets')}>
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      </ConsolePage>
    );
  }
  const { market } = data;
  const outstanding = data.prerequisites.filter(({ met }) => !met).length;
  return (
    <ConsolePage
      title={countryName(market.country)}
      actions={
        <div className="cluster">
          <ButtonLink to={`${consoleBase}/markets/${market.id}/edit`} variant="secondary">
            {tc('console.marketForm.change')}
          </ButtonLink>
          <ButtonLink to={`${consoleBase}/markets/${market.id}/state`} variant="secondary">
            {tc('console.marketState.title')}
          </ButtonLink>
        </div>
      }
    >
      <p>
        <TextLink to={`${consoleBase}/markets`}>{tc('console.markets.back')}</TextLink>
      </p>
      <NothingLimitedYet />
      {data.requestId && (
        <InlineAlert tone="info" title={tc('console.market.requestOpen')}>
          <TextLink to={`${consoleBase}/approvals/${data.requestId}`}>
            {tc('console.tenant.requestOpenLink')}
          </TextLink>
        </InlineAlert>
      )}
      <Tabs
        label={tc('console.market.sections')}
        items={[
          {
            id: 'overview',
            label: tc('console.market.overview'),
            content: <Overview profile={data} />,
          },
          {
            id: 'checklist',
            label: tc('console.market.checklist', { count: outstanding }),
            content: <Checklist profile={data} />,
          },
          {
            id: 'activity',
            label: tc('console.market.activity'),
            content: (
              <RecordHistory
                query={marketHistoryQuery(person, market.id)}
                title={tc('console.market.activity')}
                empty={tc('console.market.activityNone')}
              />
            ),
          },
        ]}
      />
    </ConsolePage>
  );
}

function yesNo(on: boolean): string {
  return tc(on ? 'console.market.on' : 'console.market.off');
}

function Overview({ profile: { market } }: { profile: MarketProfile }): ReactNode {
  const { settings } = market;
  const withDefault = (list: readonly string[], fallback: string, name: (one: string) => string) =>
    list
      .map((one) =>
        one === fallback ? tc('console.market.isDefault', { name: name(one) }) : name(one),
      )
      .join(', ');
  return (
    <DescriptionList
      items={[
        { label: tc('console.markets.country'), value: <code>{market.country}</code> },
        { label: tc('console.markets.state'), value: <MarketState status={market.status} /> },
        {
          label: tc('console.market.organizerRegistration'),
          value: yesNo(market.organizerRegistration),
        },
        { label: tc('console.market.eventPublishing'), value: yesNo(market.eventPublishing) },
        { label: tc('console.market.paidEvents'), value: yesNo(market.paidEvents) },
        {
          label: tc('console.marketForm.currencies'),
          value: withDefault(settings.currencies, settings.defaultCurrency, (code) =>
            tc('console.currencies.named', { code, name: currencyName(code) }),
          ),
        },
        {
          label: tc('console.marketForm.languages'),
          value: withDefault(settings.languages, settings.defaultLanguage, languageName),
        },
        {
          label: tc('console.marketForm.timezones'),
          value: withDefault(settings.timezones, settings.defaultTimezone, (zone) => zone),
        },
        { label: tc('console.market.callingCode'), value: settings.callingCode },
        { label: tc('console.market.note'), value: settings.note ?? tc('console.market.noNote') },
        { label: tc('console.tenants.created'), value: <Moment at={market.createdAt} /> },
        { label: tc('console.markets.updated'), value: <Moment at={market.updatedAt} /> },
      ]}
    />
  );
}

/** The launch checklist. It informs the decision to open a market; it does not block it (D-294). */
function Checklist({ profile }: { profile: MarketProfile }): ReactNode {
  return (
    <section className="stack measure" aria-labelledby="market-checklist">
      <h2 id="market-checklist">{tc('console.market.checklistTitle')}</h2>
      <p>{tc('console.market.checklistLead')}</p>
      <ul className="register-cards">
        {profile.prerequisites.map((item) => (
          <ChecklistItem key={item.item} market={profile.market.id} item={item} />
        ))}
      </ul>
    </section>
  );
}

function ChecklistItem({ market, item }: { market: string; item: MarketPrerequisite }): ReactNode {
  const [isOpen, setOpen] = useState(false);
  const name = prerequisiteName(item.item);
  return (
    <li className="register-card">
      <h3>{name}</h3>
      <p className="cluster">
        <StatusBadge tone={item.met ? 'success' : 'warning'}>
          {tc(item.met ? 'console.market.met' : 'console.market.notMet')}
        </StatusBadge>
        {item.updatedAt && (
          <span className="muted">
            <Moment at={item.updatedAt} />
          </span>
        )}
      </p>
      {item.note && <p>{item.note}</p>}
      <div>
        <Button
          variant="secondary"
          aria-label={tc('console.market.updateNamed', { name })}
          onClick={() => {
            setOpen(true);
          }}
        >
          {tc('console.market.update')}
        </Button>
      </div>
      <Dialog title={name} isOpen={isOpen} onOpenChange={setOpen}>
        {(close) => <ChecklistForm market={market} item={item} onDone={close} />}
      </Dialog>
    </li>
  );
}

function ChecklistForm({
  market,
  item,
  onDone,
}: {
  market: string;
  item: MarketPrerequisite;
  onDone: () => void;
}): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const [met, setMet] = useState(item.met);
  const [note, setNote] = useState(item.note ?? '');
  const unchanged = met === item.met && note.trim() === (item.note ?? '');
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        void run(
          async () => {
            await apiSend(
              'put',
              ['/api/v1/staff/markets/{id}/prerequisites/{item}', market, item.item],
              { met, ...(note.trim() ? { note: note.trim() } : {}) },
            );
            return true;
          },
          () => tc('console.market.checklistSaved'),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      {problem}
      <div className="check-field" data-switch>
        <input
          id={`met-${item.item}`}
          type="checkbox"
          role="switch"
          className="switch"
          checked={met}
          onChange={(event) => {
            setMet(event.target.checked);
          }}
        />
        <label htmlFor={`met-${item.item}`}>{tc('console.market.met')}</label>
      </div>
      <div className="field">
        <label className="field-label" htmlFor={`note-${item.item}`}>
          {tc('console.market.note')}{' '}
          <span className="field-optional">{tc('console.market.optional')}</span>
        </label>
        <textarea
          id={`note-${item.item}`}
          className="input"
          maxLength={1000}
          rows={3}
          value={note}
          onChange={(event) => {
            setNote(event.target.value);
          }}
        />
      </div>
      <div>
        <Button
          type="submit"
          isDisabled={unchanged}
          isPending={isBusy}
          pendingLabel={tc('console.change.saving')}
        >
          {tc('console.market.save')}
        </Button>
      </div>
      {identity}
    </form>
  );
}
