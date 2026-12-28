import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';

import { ApiError, apiAsk, apiSend } from '../../shared/api/client';
import { tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { Dialog } from '../../shared/ui/dialog';
import { Coins } from '../../shared/ui/icons';
import { StatusBadge } from '../../shared/ui/status-badge';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { ConsolePage, NotAllowed } from './console-page';
import { MARKETS_PERMISSION } from './markets-page';
import { currenciesQuery, currencyHistoryQuery, type CurrencyEntry } from './queries';
import { RecordHistory } from './record-history';
import { ConsoleUnread } from './refusal';
import { useChange } from './use-change';
import { useConsole } from './use-console';
import { ReasonInput, registerProblem } from './register-form';
import { currencyName } from './words';

export function EnabledBadge({ status }: { status: string }): ReactNode {
  return (
    <StatusBadge tone={status === 'enabled' ? 'success' : 'neutral'}>
      {tc(status === 'enabled' ? 'console.registers.enabled' : 'console.registers.disabled')}
    </StatusBadge>
  );
}

/** The currencies markets may offer (D-294). None is a default anywhere until a market picks it. */
export function CurrenciesPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.menu.currencies')} lead={tc('console.currencies.lead')}>
      {may(MARKETS_PERMISSION) ? <Register /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Register(): ReactNode {
  const { person } = useConsole();
  const { data, error, refetch } = useQuery(currenciesQuery(person));
  const [adding, setAdding] = useState(false);
  const [managing, setManaging] = useState<CurrencyEntry>();
  const columns: readonly Column<CurrencyEntry>[] = [
    {
      id: 'code',
      header: tc('console.currencies.currency'),
      role: 'identifier',
      cell: ({ code }) => tc('console.currencies.named', { code, name: currencyName(code) }),
    },
    {
      id: 'status',
      header: tc('console.registers.status'),
      role: 'status',
      cell: ({ status }) => <EnabledBadge status={status} />,
    },
    {
      id: 'decimals',
      header: tc('console.currencies.decimals'),
      align: 'end',
      cell: ({ decimals }) => decimals,
    },
    {
      id: 'markets',
      header: tc('console.registers.markets'),
      align: 'end',
      priority: true,
      cell: ({ markets }) => markets,
    },
    {
      id: 'manage',
      header: tc('console.registers.actions'),
      cell: (entry) => (
        <Button
          variant="secondary"
          aria-label={tc('console.registers.manageNamed', { name: entry.code })}
          onClick={() => {
            setManaging(entry);
          }}
        >
          {tc('console.registers.manage')}
        </Button>
      ),
    },
  ];
  const known = (data?.known ?? []).filter(
    (code) => !data?.items.some((entry) => entry.code === code),
  );
  return (
    <>
      <div>
        <Button
          isDisabled={!data}
          onClick={() => {
            setAdding(true);
          }}
        >
          {tc('console.currencies.add')}
        </Button>
      </div>
      <DataRegister
        label={tc('console.currencies.register')}
        rows={data?.items ?? []}
        rowKey={({ id }) => id}
        rowLabel={({ code }) => code}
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
        empty={<EmptyState icon={Coins} title={tc('console.currencies.none')} />}
      />
      <Dialog title={tc('console.currencies.add')} isOpen={adding} onOpenChange={setAdding}>
        {(close) => <AddForm known={known} onDone={close} />}
      </Dialog>
      <Dialog
        title={
          managing
            ? tc('console.currencies.named', {
                code: managing.code,
                name: currencyName(managing.code),
              })
            : ''
        }
        isOpen={managing !== undefined}
        onOpenChange={(open) => {
          if (!open) setManaging(undefined);
        }}
      >
        {(close) => managing && <ManageForm entry={managing} onDone={close} />}
      </Dialog>
    </>
  );
}

function AddForm({ known, onDone }: { known: readonly string[]; onDone: () => void }): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const [code, setCode] = useState('');
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        if (!code || !reason.trim()) {
          setFault(
            tc(!code ? 'console.currencies.problems.code' : 'console.change.problems.reason'),
          );
          return;
        }
        setFault(undefined);
        void run(
          async () => {
            try {
              await apiAsk(
                'post',
                '/api/v1/staff/currencies',
                (body) => typeof body.id === 'string',
                {
                  code,
                  reason: reason.trim(),
                },
              );
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                setFault(registerProblem(refused.fields[0]?.code ?? ''));
                return false;
              }
              throw refused;
            }
            return true;
          },
          () => tc('console.currencies.added', { code }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <div className="field">
        <label className="field-label" htmlFor="currency-code">
          {tc('console.currencies.currency')}
        </label>
        <p className="field-description" id="currency-code-hint">
          {tc('console.currencies.addHint')}
        </p>
        <select
          id="currency-code"
          className="select"
          aria-describedby="currency-code-hint"
          value={code}
          onChange={(event) => {
            setCode(event.target.value);
          }}
        >
          <option value="">{tc('console.marketForm.choose')}</option>
          {known.map((one) => (
            <option key={one} value={one}>
              {tc('console.currencies.named', { code: one, name: currencyName(one) })}
            </option>
          ))}
        </select>
      </div>
      <ReasonInput id="currency-add-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.currencies.add')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

function ManageForm({ entry, onDone }: { entry: CurrencyEntry; onDone: () => void }): ReactNode {
  const { person } = useConsole();
  const { run, isBusy, problem, identity } = useChange();
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  const enabling = entry.status !== 'enabled';
  return (
    <div className="stack">
      <DescriptionList
        items={[
          { label: tc('console.registers.status'), value: <EnabledBadge status={entry.status} /> },
          { label: tc('console.currencies.decimals'), value: entry.decimals },
          { label: tc('console.registers.markets'), value: entry.markets },
        ]}
      />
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
                await apiSend('post', ['/api/v1/staff/currencies/{id}/status', entry.id], {
                  status: enabling ? 'enabled' : 'disabled',
                  version: entry.version,
                  reason: reason.trim(),
                });
              } catch (refused) {
                if (refused instanceof ApiError && refused.fields.length > 0) {
                  setFault(registerProblem(refused.fields[0]?.code ?? ''));
                  return false;
                }
                throw refused;
              }
              return true;
            },
            () =>
              tc(enabling ? 'console.registers.enabledDone' : 'console.registers.disabledDone', {
                name: entry.code,
              }),
          ).then((done) => {
            if (done) onDone();
          });
        }}
      >
        <p>{tc(enabling ? 'console.currencies.enableLead' : 'console.currencies.disableLead')}</p>
        {problem}
        {fault && <InlineAlert tone="error" title={fault} announce />}
        <ReasonInput id={`currency-${entry.id}-reason`} value={reason} onChange={setReason} />
        <div>
          <Button
            type="submit"
            variant={enabling ? 'primary' : 'danger'}
            isPending={isBusy}
            pendingLabel={tc('console.change.saving')}
          >
            {tc(enabling ? 'console.registers.enable' : 'console.registers.disable')}
          </Button>
        </div>
        {identity}
      </form>
      <RecordHistory
        query={currencyHistoryQuery(person, entry.id)}
        title={tc('console.registers.history')}
        empty={tc('console.registers.historyNone')}
      />
    </div>
  );
}
