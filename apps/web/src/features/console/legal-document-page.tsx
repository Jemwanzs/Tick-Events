import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useNavigate, useParams } from 'react-router';

import { ApiError, apiAsk } from '../../shared/api/client';
import { tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { Dialog } from '../../shared/ui/dialog';
import { Scale } from '../../shared/ui/icons';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { Tabs } from '../../shared/ui/tabs';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import {
  acceptanceName,
  audienceName,
  kindName,
  LEGAL_MANAGE,
  LegalState,
  legalProblem,
  legalVersionPath,
  placeName,
} from './legal-page';
import {
  legalDocumentQuery,
  legalHistoryQuery,
  type LegalProfile,
  type LegalVersionEntry,
} from './queries';
import { RecordHistory } from './record-history';
import { ConsoleUnread } from './refusal';
import { useChange } from './use-change';
import { useConsole } from './use-console';

/** One legal document: what it is for, its versions newest first, and what was done to it. */
export function LegalDocumentPage(): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(LEGAL_MANAGE);
  const { data, error, refetch } = useQuery({
    ...legalDocumentQuery(person, id),
    enabled: allowed,
  });
  if (!allowed) {
    return (
      <ConsolePage title={tc('console.menu.legal')}>
        <NotAllowed />
      </ConsolePage>
    );
  }
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    return (
      <ConsolePage title={tc('console.menu.legal')}>
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      </ConsolePage>
    );
  }
  const { document } = data;
  return (
    <ConsolePage
      title={tc('console.legal.rowLabel', { title: document.title, reference: document.reference })}
      actions={<Actions profile={data} />}
    >
      <p>
        <TextLink to={`${consoleBase}/legal`}>{tc('console.legal.back')}</TextLink>
      </p>
      {data.requestId && (
        <InlineAlert tone="info" title={tc('console.legal.requestOpen')}>
          <TextLink to={`${consoleBase}/approvals/${data.requestId}`}>
            {tc('console.tenant.requestOpenLink')}
          </TextLink>
        </InlineAlert>
      )}
      {!document.inForce && (
        <InlineAlert tone="warning" title={tc('console.legal.notInForce')}>
          {tc('console.legal.notInForceHint')}
        </InlineAlert>
      )}
      <DescriptionList
        items={[
          { label: tc('console.legal.reference'), value: <code>{document.reference}</code> },
          { label: tc('console.legal.kind'), value: kindName(document.kind) },
          { label: tc('console.legal.audience'), value: audienceName(document.audience) },
          { label: tc('console.legal.country'), value: placeName(document.country) },
          {
            label: tc('console.legal.inForce'),
            value: document.inForce ? (
              <TextLink to={legalVersionPath(document.id, document.inForce.id)}>
                {tc('console.legal.inForceNumber', { number: document.inForce.number })}
              </TextLink>
            ) : (
              tc('console.legal.none')
            ),
          },
          ...(document.scheduled?.effectiveFrom
            ? [
                {
                  label: tc('console.legal.scheduled'),
                  value: (
                    <>
                      {tc('console.legal.scheduledNumber', { number: document.scheduled.number })}
                      {', '}
                      <Moment at={document.scheduled.effectiveFrom} />
                    </>
                  ),
                },
              ]
            : []),
        ]}
      />
      <Tabs
        label={tc('console.legal.sections')}
        items={[
          {
            id: 'versions',
            label: tc('console.legal.versions'),
            content: <Versions profile={data} />,
          },
          {
            id: 'activity',
            label: tc('console.market.activity'),
            content: (
              <RecordHistory
                query={legalHistoryQuery(person, document.id)}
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

function Actions({ profile }: { profile: LegalProfile }): ReactNode {
  const [starting, setStarting] = useState(false);
  const draft = profile.versions.find(({ state }) => state === 'draft');
  if (draft) {
    return (
      <ButtonLink to={legalVersionPath(profile.document.id, draft.id)} variant="secondary">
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

function Versions({ profile }: { profile: LegalProfile }): ReactNode {
  const columns: readonly Column<LegalVersionEntry>[] = [
    {
      id: 'number',
      header: tc('console.plan.version'),
      role: 'identifier',
      cell: ({ id, number }) => (
        <TextLink to={legalVersionPath(profile.document.id, id)}>
          {tc('console.plans.versionNumber', { number })}
        </TextLink>
      ),
    },
    {
      id: 'state',
      header: tc('console.registers.status'),
      role: 'status',
      cell: ({ state }) => <LegalState state={state} />,
    },
    { id: 'title', header: tc('console.legal.title'), priority: true, cell: ({ title }) => title },
    {
      id: 'acceptance',
      header: tc('console.legal.acceptance'),
      cell: ({ acceptance }) => acceptanceName(acceptance),
    },
    {
      id: 'effective',
      header: tc('console.legal.effectiveFrom'),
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
      label={tc('console.legal.versions')}
      rows={profile.versions}
      rowKey={({ id }) => id}
      rowLabel={({ number }) => tc('console.plans.versionNumber', { number })}
      columns={columns}
      empty={<EmptyState icon={Scale} title={tc('console.plan.noVersions')} />}
    />
  );
}

function StartDraftForm({
  profile,
  onDone,
}: {
  profile: LegalProfile;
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
                ['/api/v1/staff/legal/{id}/versions', profile.document.id],
                (body) => typeof body.id === 'string',
                { reason: null },
              );
              return made.id;
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                const [first] = refused.fields;
                setFault(legalProblem(first?.field ?? '', first?.code ?? ''));
                return false;
              }
              throw refused;
            }
          },
          () => tc('console.plan.draftStarted'),
        ).then((id) => {
          if (id) {
            onDone();
            void navigate(`${legalVersionPath(profile.document.id, id)}/edit`);
          }
        });
      }}
    >
      <p>{tc('console.legal.startDraftLead', { number: newest?.number ?? 1 })}</p>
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
