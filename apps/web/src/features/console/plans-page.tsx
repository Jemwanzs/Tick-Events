import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useNavigate } from 'react-router';

import { ApiError, apiAsk } from '../../shared/api/client';
import { knownText, tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Button } from '../../shared/ui/button';
import { Dialog } from '../../shared/ui/dialog';
import { Receipt } from '../../shared/ui/icons';
import { TextLink } from '../../shared/ui/link';
import { StatusBadge, type StatusTone } from '../../shared/ui/status-badge';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { plansQuery, type PlanCatalogue, type PlanEntry } from './queries';
import { ConsoleUnread } from './refusal';
import { ReasonInput } from './register-form';
import { useChange } from './use-change';
import { useConsole } from './use-console';

/** Plans with versions (D-304). */
export const PLANS_READ = 'platform.plans.read';
export const PLANS_CREATE = 'platform.plans.create';
export const PLANS_PUBLISH = 'platform.plans.publish';

const tones: Partial<Record<string, StatusTone>> = {
  published: 'success',
  retired: 'warning',
};

/** A version's state, in words and never by colour alone. */
export function VersionState({ state }: { state: string }): ReactNode {
  return (
    <StatusBadge tone={tones[state] ?? 'neutral'}>
      {knownText(`console.plan.state.${state}`) ?? tc('console.plan.state.other')}
    </StatusBadge>
  );
}

export function billingName(billing: string): string {
  return knownText(`console.plan.billing.${billing}`) ?? tc('console.plan.billing.other');
}

/** Says plainly that plans set terms and nothing more, so a published plan is not taken for a charge. */
export function NothingChargedYet(): ReactNode {
  return (
    <InlineAlert tone="info" title={tc('console.plans.notYet')}>
      {tc('console.plans.notYetHint')}
    </InlineAlert>
  );
}

export function PlansPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.menu.plans')} lead={tc('console.plans.lead')}>
      {may(PLANS_READ) ? <Register /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Register(): ReactNode {
  const { person, may } = useConsole();
  const { data, error, refetch } = useQuery(plansQuery(person));
  const [adding, setAdding] = useState(false);
  const columns: readonly Column<PlanEntry>[] = [
    {
      id: 'name',
      header: tc('console.plans.name'),
      role: 'identifier',
      cell: ({ id, name }) => <TextLink to={`${consoleBase}/plans/${id}`}>{name}</TextLink>,
    },
    {
      id: 'status',
      header: tc('console.registers.status'),
      role: 'status',
      cell: ({ published }) => <VersionState state={published ? 'published' : 'unpublished'} />,
    },
    {
      id: 'reference',
      header: tc('console.plans.reference'),
      priority: true,
      cell: ({ reference }) => <code>{reference}</code>,
    },
    {
      id: 'billing',
      header: tc('console.plans.billing'),
      cell: ({ published }) => (published ? billingName(published.billing) : '–'),
    },
    {
      id: 'versions',
      header: tc('console.plans.current'),
      cell: ({ published, draft }) =>
        [
          published && tc('console.plans.versionNumber', { number: published.number }),
          draft !== undefined && tc('console.plans.draftNumber', { number: draft }),
        ]
          .filter(Boolean)
          .join(', '),
    },
    {
      id: 'created',
      header: tc('console.tenants.created'),
      cell: ({ createdAt }) => <Moment at={createdAt} />,
    },
  ];
  return (
    <>
      <NothingChargedYet />
      {may(PLANS_CREATE) && (
        <div>
          <Button
            isDisabled={!data}
            onClick={() => {
              setAdding(true);
            }}
          >
            {tc('console.plans.add')}
          </Button>
        </div>
      )}
      <DataRegister
        label={tc('console.plans.register')}
        rows={data?.items ?? []}
        rowKey={({ id }) => id}
        rowLabel={({ name, reference }) => tc('console.plans.rowLabel', { name, reference })}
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
        empty={<EmptyState icon={Receipt} title={tc('console.plans.none')} />}
      />
      <Dialog title={tc('console.plans.add')} isOpen={adding} onOpenChange={setAdding}>
        {(close) => data && <AddForm catalogue={data.catalogue} onDone={close} />}
      </Dialog>
    </>
  );
}

/** A refusal of one field, in words. */
export function planProblem(field: string, code: string): string {
  return (
    knownText(`console.plans.problems.${field}.${code}`) ??
    knownText(`console.plans.problems.${code}`) ??
    knownText(`console.registers.problems.${code}`) ??
    tc('console.change.problems.NOT_VALID')
  );
}

function AddForm({
  catalogue,
  onDone,
}: {
  catalogue: PlanCatalogue;
  onDone: () => void;
}): ReactNode {
  const navigate = useNavigate();
  const { run, isBusy, problem, identity } = useChange();
  const [reference, setReference] = useState('');
  const [name, setName] = useState('');
  const [billing, setBilling] = useState('monthly');
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const missing = !reference.trim()
          ? 'console.plans.problems.reference.REQUIRED'
          : !name.trim()
            ? 'console.plans.problems.name.REQUIRED'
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
                '/api/v1/staff/plans',
                (body) => typeof body.id === 'string' && typeof body.versionId === 'string',
                {
                  reference: reference.trim(),
                  terms: {
                    name: name.trim(),
                    description: null,
                    billing,
                    trialDays: 0,
                    graceDays: 0,
                    markets: [],
                    note: null,
                    prices: [],
                    entitlements: [],
                  },
                  reason: reason.trim(),
                },
              );
              return made;
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                const [first] = refused.fields;
                setFault(planProblem(first?.field ?? '', first?.code ?? ''));
                return false;
              }
              throw refused;
            }
          },
          () => tc('console.plans.added', { name: name.trim() }),
        ).then((made) => {
          if (made) {
            onDone();
            void navigate(`${consoleBase}/plans/${made.id}/versions/${made.versionId}/edit`);
          }
        });
      }}
    >
      <p>{tc('console.plans.addLead')}</p>
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <div className="field">
        <label className="field-label" htmlFor="plan-reference">
          {tc('console.plans.reference')}
        </label>
        <p className="field-description" id="plan-reference-hint">
          {tc('console.plans.referenceHint')}
        </p>
        <input
          id="plan-reference"
          className="input"
          autoComplete="off"
          spellCheck={false}
          maxLength={40}
          aria-describedby="plan-reference-hint"
          value={reference}
          onChange={(event) => {
            setReference(event.target.value.toLowerCase());
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="plan-name">
          {tc('console.plans.name')}
        </label>
        <input
          id="plan-name"
          className="input"
          autoComplete="off"
          maxLength={80}
          value={name}
          onChange={(event) => {
            setName(event.target.value);
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="plan-billing">
          {tc('console.plans.billing')}
        </label>
        <select
          id="plan-billing"
          className="select"
          value={billing}
          onChange={(event) => {
            setBilling(event.target.value);
          }}
        >
          {catalogue.billing.map((one) => (
            <option key={one} value={one}>
              {billingName(one)}
            </option>
          ))}
        </select>
      </div>
      <ReasonInput id="plan-add-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.plans.add')}
        </Button>
      </div>
      {identity}
    </form>
  );
}
