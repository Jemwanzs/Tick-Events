import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useNavigate, useParams } from 'react-router';

import { ApiError, apiAsk } from '../../shared/api/client';
import { tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Button } from '../../shared/ui/button';
import { Dialog } from '../../shared/ui/dialog';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { Receipt } from '../../shared/ui/icons';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { Tabs } from '../../shared/ui/tabs';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import {
  billingName,
  NothingChargedYet,
  planProblem,
  PLANS_CREATE,
  PLANS_READ,
  VersionState,
} from './plans-page';
import { versionPath } from './plan-version-page';
import { planHistoryQuery, planQuery, type PlanProfile, type VersionEntry } from './queries';
import { RecordHistory } from './record-history';
import { ConsoleUnread } from './refusal';
import { useChange } from './use-change';
import { useConsole } from './use-console';

/** One plan: its versions, newest first, and what was done to it. */
export function PlanPage(): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(PLANS_READ);
  const { data, error, refetch } = useQuery({ ...planQuery(person, id), enabled: allowed });
  if (!allowed) {
    return (
      <ConsolePage title={tc('console.menu.plans')}>
        <NotAllowed />
      </ConsolePage>
    );
  }
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    return (
      <ConsolePage title={tc('console.menu.plans')}>
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      </ConsolePage>
    );
  }
  const { plan } = data;
  return (
    <ConsolePage
      title={tc('console.plans.rowLabel', { name: plan.name, reference: plan.reference })}
      actions={<Actions profile={data} />}
    >
      <p>
        <TextLink to={`${consoleBase}/plans`}>{tc('console.plans.back')}</TextLink>
      </p>
      <NothingChargedYet />
      {data.requestId && (
        <InlineAlert tone="info" title={tc('console.plan.requestOpen')}>
          <TextLink to={`${consoleBase}/approvals/${data.requestId}`}>
            {tc('console.tenant.requestOpenLink')}
          </TextLink>
        </InlineAlert>
      )}
      {!plan.published && (
        <InlineAlert tone="warning" title={tc('console.plan.offeredToNobody')}>
          {tc('console.plan.offeredToNobodyHint')}
        </InlineAlert>
      )}
      <Tabs
        label={tc('console.plan.sections')}
        items={[
          {
            id: 'versions',
            label: tc('console.plan.versions'),
            content: <Versions profile={data} />,
          },
          {
            id: 'activity',
            label: tc('console.market.activity'),
            content: (
              <RecordHistory
                query={planHistoryQuery(person, plan.id)}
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

function Actions({ profile }: { profile: PlanProfile }): ReactNode {
  const { may } = useConsole();
  const [starting, setStarting] = useState(false);
  const draft = profile.versions.find(({ state }) => state === 'draft');
  if (!may(PLANS_CREATE)) return null;
  if (draft) {
    return (
      <ButtonLink to={versionPath(profile.plan.id, draft.id)} variant="secondary">
        {tc('console.plan.openDraft', { number: draft.number })}
      </ButtonLink>
    );
  }
  return (
    <>
      <Button
        variant="secondary"
        onClick={() => {
          setStarting(true);
        }}
      >
        {tc('console.plan.startDraft')}
      </Button>
      <Dialog title={tc('console.plan.startDraft')} isOpen={starting} onOpenChange={setStarting}>
        {(close) => <StartDraftForm profile={profile} onDone={close} />}
      </Dialog>
    </>
  );
}

function Versions({ profile }: { profile: PlanProfile }): ReactNode {
  const columns: readonly Column<VersionEntry>[] = [
    {
      id: 'number',
      header: tc('console.plan.version'),
      role: 'identifier',
      cell: ({ id, number }) => (
        <TextLink to={versionPath(profile.plan.id, id)}>
          {tc('console.plans.versionNumber', { number })}
        </TextLink>
      ),
    },
    {
      id: 'state',
      header: tc('console.registers.status'),
      role: 'status',
      cell: ({ state }) => <VersionState state={state} />,
    },
    { id: 'name', header: tc('console.plans.name'), priority: true, cell: ({ name }) => name },
    {
      id: 'billing',
      header: tc('console.plans.billing'),
      cell: ({ billing }) => billingName(billing),
    },
    {
      id: 'effective',
      header: tc('console.plan.effectiveFrom'),
      cell: ({ effectiveFrom }) => (effectiveFrom ? <Moment at={effectiveFrom} /> : '–'),
    },
    {
      id: 'updated',
      header: tc('console.markets.updated'),
      cell: ({ updatedAt }) => <Moment at={updatedAt} />,
    },
  ];
  return (
    <DataRegister
      label={tc('console.plan.versions')}
      rows={profile.versions}
      rowKey={({ id }) => id}
      rowLabel={({ number }) => tc('console.plans.versionNumber', { number })}
      columns={columns}
      empty={<EmptyState icon={Receipt} title={tc('console.plan.noVersions')} />}
    />
  );
}

function StartDraftForm({
  profile,
  onDone,
}: {
  profile: PlanProfile;
  onDone: () => void;
}): ReactNode {
  const navigate = useNavigate();
  const { run, isBusy, problem, identity } = useChange();
  const [fault, setFault] = useState<string>();
  const [newest] = profile.versions;
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        setFault(undefined);
        void run(
          async () => {
            try {
              const made = await apiAsk(
                'post',
                ['/api/v1/staff/plans/{id}/versions', profile.plan.id],
                (body) => typeof body.id === 'string',
                { reason: null },
              );
              return made.id;
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                const [first] = refused.fields;
                setFault(planProblem(first?.field ?? '', first?.code ?? ''));
                return false;
              }
              throw refused;
            }
          },
          () => tc('console.plan.draftStarted'),
        ).then((id) => {
          if (id) {
            onDone();
            void navigate(`${versionPath(profile.plan.id, id)}/edit`);
          }
        });
      }}
    >
      <p>{tc('console.plan.startDraftLead', { number: newest?.number ?? 1 })}</p>
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.plan.startDraft')}
        </Button>
      </div>
      {identity}
    </form>
  );
}
