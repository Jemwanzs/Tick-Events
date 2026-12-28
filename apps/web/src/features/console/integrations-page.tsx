import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useNavigate } from 'react-router';

import { ApiError, apiAsk } from '../../shared/api/client';
import { knownText, tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Button } from '../../shared/ui/button';
import { Dialog } from '../../shared/ui/dialog';
import { Plug } from '../../shared/ui/icons';
import { TextLink } from '../../shared/ui/link';
import { StatusBadge, type StatusTone } from '../../shared/ui/status-badge';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { integrationsQuery, type IntegrationEntry, type Integrations } from './queries';
import { ConsoleUnread } from './refusal';
import { ReasonInput } from './register-form';
import { useChange } from './use-change';
import { useConsole } from './use-console';

/** The integration register and its credentials (D-296). */
export const INTEGRATIONS_PERMISSION = 'platform.integrations.configure';

/** Never green: configured says credentials are in place, not that anything works (P005 §24). */
const tones: Partial<Record<string, StatusTone>> = {
  configured: 'info',
  disabled: 'warning',
};

export function IntegrationStatus({ status }: { status: string }): ReactNode {
  return (
    <StatusBadge tone={tones[status] ?? 'neutral'}>
      {knownText(`console.integration.status.${status}`) ?? tc('console.integration.status.other')}
    </StatusBadge>
  );
}

export function categoryName(category: string): string {
  return (
    knownText(`console.integration.category.${category}`) ??
    tc('console.integration.category.other')
  );
}

export function environmentName(environment: string): string {
  return (
    knownText(`console.integration.environment.${environment}`) ??
    tc('console.integration.environment.other')
  );
}

/** Says plainly that nothing is connected or checked yet, so a listed provider is not mistaken for a working one. */
export function NothingConnectedYet(): ReactNode {
  return (
    <InlineAlert tone="info" title={tc('console.integrations.notYet')}>
      {tc('console.integrations.notYetHint')}
    </InlineAlert>
  );
}

/** Codes typed with commas or spaces between them, in capitals, without repeats. */
export function codesIn(text: string): string[] {
  const codes = text
    .split(/[\s,]+/)
    .map((code) => code.trim().toUpperCase())
    .filter((code) => code.length > 0);
  return [...new Set(codes)];
}

export function IntegrationsPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.menu.integrations')} lead={tc('console.integrations.lead')}>
      {may(INTEGRATIONS_PERMISSION) ? <Register /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Register(): ReactNode {
  const { person } = useConsole();
  const { data, error, refetch } = useQuery(integrationsQuery(person));
  const [adding, setAdding] = useState(false);
  const columns: readonly Column<IntegrationEntry>[] = [
    {
      id: 'provider',
      header: tc('console.integrations.provider'),
      role: 'identifier',
      cell: ({ id, provider }) => (
        <TextLink to={`${consoleBase}/integrations/${id}`}>{provider}</TextLink>
      ),
    },
    {
      id: 'status',
      header: tc('console.registers.status'),
      role: 'status',
      cell: ({ status }) => <IntegrationStatus status={status} />,
    },
    {
      id: 'category',
      header: tc('console.integrations.category'),
      cell: ({ category }) => categoryName(category),
    },
    {
      id: 'environment',
      header: tc('console.integrations.environment'),
      priority: true,
      cell: ({ environment }) => environmentName(environment),
    },
    {
      id: 'updated',
      header: tc('console.markets.updated'),
      cell: ({ updatedAt }) => <Moment at={updatedAt} />,
    },
  ];
  return (
    <>
      <NothingConnectedYet />
      <div>
        <Button
          isDisabled={!data}
          onClick={() => {
            setAdding(true);
          }}
        >
          {tc('console.integrations.add')}
        </Button>
      </div>
      <DataRegister
        label={tc('console.integrations.register')}
        rows={data?.items ?? []}
        rowKey={({ id }) => id}
        rowLabel={({ provider, environment }) =>
          tc('console.integrations.rowLabel', {
            provider,
            environment: environmentName(environment),
          })
        }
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
        empty={<EmptyState icon={Plug} title={tc('console.integrations.none')} />}
      />
      <Dialog title={tc('console.integrations.add')} isOpen={adding} onOpenChange={setAdding}>
        {(close) => data && <AddForm register={data} onDone={close} />}
      </Dialog>
    </>
  );
}

function problemText(code: string): string {
  return (
    knownText(`console.integrations.problems.${code}`) ??
    knownText(`console.registers.problems.${code}`) ??
    tc('console.change.problems.NOT_VALID')
  );
}

function AddForm({ register, onDone }: { register: Integrations; onDone: () => void }): ReactNode {
  const navigate = useNavigate();
  const { run, isBusy, problem, identity } = useChange();
  const [provider, setProvider] = useState('');
  const [category, setCategory] = useState('');
  const [environment, setEnvironment] = useState('sandbox');
  const [markets, setMarkets] = useState('');
  const [currencies, setCurrencies] = useState('');
  const [note, setNote] = useState('');
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const missing = !provider.trim()
          ? 'console.integrations.problems.provider'
          : !category
            ? 'console.integrations.problems.category'
            : !reason.trim()
              ? 'console.change.problems.reason'
              : undefined;
        if (missing) {
          setFault(tc(missing));
          return;
        }
        setFault(undefined);
        void run(
          async () => {
            try {
              const made = await apiAsk(
                'post',
                '/api/v1/staff/integrations',
                (body) => typeof body.id === 'string',
                {
                  provider: provider.trim(),
                  category,
                  environment,
                  settings: {
                    markets: codesIn(markets),
                    currencies: codesIn(currencies),
                    note: note.trim() || null,
                  },
                  reason: reason.trim(),
                },
              );
              return made.id;
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                const [first] = refused.fields;
                setFault(
                  first?.field === 'markets' || first?.field === 'currencies'
                    ? tc(`console.integrations.problems.${first.field}`)
                    : problemText(first?.code ?? ''),
                );
                return false;
              }
              throw refused;
            }
          },
          () => tc('console.integrations.added', { provider: provider.trim() }),
        ).then((id) => {
          if (id) {
            onDone();
            void navigate(`${consoleBase}/integrations/${id}`);
          }
        });
      }}
    >
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <div className="field">
        <label className="field-label" htmlFor="integration-provider">
          {tc('console.integrations.provider')}
        </label>
        <input
          id="integration-provider"
          className="input"
          autoComplete="off"
          maxLength={80}
          value={provider}
          onChange={(event) => {
            setProvider(event.target.value);
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="integration-category">
          {tc('console.integrations.category')}
        </label>
        <select
          id="integration-category"
          className="select"
          value={category}
          onChange={(event) => {
            setCategory(event.target.value);
          }}
        >
          <option value="">{tc('console.marketForm.choose')}</option>
          {register.categories.map(({ key, group }) => (
            <option key={key} value={key}>
              {tc('console.integrations.categoryInGroup', {
                category: categoryName(key),
                group:
                  knownText(`console.integration.group.${group}`) ??
                  tc('console.integration.group.other'),
              })}
            </option>
          ))}
        </select>
      </div>
      <fieldset className="field">
        <legend className="field-label">{tc('console.integrations.environment')}</legend>
        <p className="field-description">{tc('console.integrations.environmentHint')}</p>
        {register.environments.map((one) => (
          <div className="check-field" key={one}>
            <input
              id={`integration-environment-${one}`}
              type="radio"
              name="integration-environment"
              checked={environment === one}
              onChange={() => {
                setEnvironment(one);
              }}
            />
            <label htmlFor={`integration-environment-${one}`}>{environmentName(one)}</label>
          </div>
        ))}
      </fieldset>
      <SettingsFields
        markets={markets}
        currencies={currencies}
        note={note}
        onMarkets={setMarkets}
        onCurrencies={setCurrencies}
        onNote={setNote}
      />
      <ReasonInput id="integration-add-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.integrations.add')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

/** Where and in what a provider works, by its own account, and a note. */
export function SettingsFields({
  markets,
  currencies,
  note,
  onMarkets,
  onCurrencies,
  onNote,
}: {
  markets: string;
  currencies: string;
  note: string;
  onMarkets: (value: string) => void;
  onCurrencies: (value: string) => void;
  onNote: (value: string) => void;
}): ReactNode {
  return (
    <>
      <div className="field">
        <label className="field-label" htmlFor="integration-markets">
          {tc('console.integrations.markets')}{' '}
          <span className="field-optional">{tc('console.market.optional')}</span>
        </label>
        <p className="field-description" id="integration-markets-hint">
          {tc('console.integrations.marketsHint')}
        </p>
        <input
          id="integration-markets"
          className="input"
          autoComplete="off"
          aria-describedby="integration-markets-hint"
          value={markets}
          onChange={(event) => {
            onMarkets(event.target.value);
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="integration-currencies">
          {tc('console.integrations.currencies')}{' '}
          <span className="field-optional">{tc('console.market.optional')}</span>
        </label>
        <p className="field-description" id="integration-currencies-hint">
          {tc('console.integrations.currenciesHint')}
        </p>
        <input
          id="integration-currencies"
          className="input"
          autoComplete="off"
          aria-describedby="integration-currencies-hint"
          value={currencies}
          onChange={(event) => {
            onCurrencies(event.target.value);
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="integration-note">
          {tc('console.market.note')}{' '}
          <span className="field-optional">{tc('console.market.optional')}</span>
        </label>
        <p className="field-description" id="integration-note-hint">
          {tc('console.integrations.noteHint')}
        </p>
        <textarea
          id="integration-note"
          className="input"
          maxLength={1000}
          rows={3}
          aria-describedby="integration-note-hint"
          value={note}
          onChange={(event) => {
            onNote(event.target.value);
          }}
        />
      </div>
    </>
  );
}
