import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useNavigate } from 'react-router';

import { ApiError, apiAsk } from '../../shared/api/client';
import { knownText, tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Button } from '../../shared/ui/button';
import { Dialog } from '../../shared/ui/dialog';
import { Flag } from '../../shared/ui/icons';
import { TextLink } from '../../shared/ui/link';
import { StatusBadge, type StatusTone } from '../../shared/ui/status-badge';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { featuresQuery, type FeatureEntry } from './queries';
import { ConsoleUnread } from './refusal';
import { ReasonInput } from './register-form';
import { useChange } from './use-change';
import { useConsole } from './use-console';

/** Feature flags (D-150, D-321). */
export const FEATURES_MANAGE = 'platform.features.manage';

const tones: Partial<Record<string, StatusTone>> = {
  active: 'success',
  stopped: 'warning',
};

/** A flag's status, in words and never by colour alone. */
export function FeatureStatus({ status }: { status: string }): ReactNode {
  return (
    <StatusBadge tone={tones[status] ?? 'neutral'}>
      {knownText(`console.feature.status.${status}`) ?? tc('console.feature.status.other')}
    </StatusBadge>
  );
}

export function onOff(enabled: boolean): string {
  return tc(enabled ? 'console.features.on' : 'console.features.off');
}

/**
 * Says plainly what a flag can do: switch a feature off or limit it, never grant a
 * permission, and nothing at all while no part of the application reads it.
 */
export function WhatAFlagDoes(): ReactNode {
  return (
    <InlineAlert tone="info" title={tc('console.features.notYet')}>
      {tc('console.features.notYetHint')}
    </InlineAlert>
  );
}

/** A refusal of one field, in words. */
export function featureProblem(field: string, code: string): string {
  return (
    knownText(`console.feature.problems.${field}.${code}`) ??
    knownText(`console.registers.problems.${code}`) ??
    tc('console.change.problems.NOT_VALID')
  );
}

/** The first refused field of a refusal, in words. */
export function firstProblem(refused: ApiError): string {
  const [first] = refused.fields;
  return featureProblem(first?.field ?? '', first?.code ?? '');
}

export function FeaturesPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.menu.features')} lead={tc('console.features.lead')}>
      {may(FEATURES_MANAGE) ? <Register /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Register(): ReactNode {
  const { person } = useConsole();
  const { data, error, refetch } = useQuery(featuresQuery(person));
  const [adding, setAdding] = useState(false);
  const columns: readonly Column<FeatureEntry>[] = [
    {
      id: 'key',
      header: tc('console.features.key'),
      role: 'identifier',
      cell: ({ id, key }) => (
        <TextLink to={`${consoleBase}/features/${id}`}>
          <code>{key}</code>
        </TextLink>
      ),
    },
    {
      id: 'status',
      header: tc('console.registers.status'),
      role: 'status',
      cell: ({ status }) => <FeatureStatus status={status} />,
    },
    {
      id: 'description',
      header: tc('console.features.description'),
      priority: true,
      cell: ({ description }) => description,
    },
    {
      id: 'general',
      header: tc('console.features.general'),
      cell: ({ enabled }) => onOff(enabled),
    },
    { id: 'rules', header: tc('console.features.rules'), cell: ({ rules }) => rules },
    {
      id: 'read',
      header: tc('console.features.read'),
      cell: ({ read }) => tc(read ? 'console.features.readYes' : 'console.features.readNo'),
    },
    {
      id: 'updated',
      header: tc('console.markets.updated'),
      cell: ({ updatedAt }) => <Moment at={updatedAt} />,
    },
  ];
  return (
    <>
      <WhatAFlagDoes />
      <div>
        <Button
          isDisabled={!data}
          onClick={() => {
            setAdding(true);
          }}
        >
          {tc('console.features.add')}
        </Button>
      </div>
      <DataRegister
        label={tc('console.features.register')}
        rows={data?.items ?? []}
        rowKey={({ id }) => id}
        rowLabel={({ key }) => tc('console.features.rowLabel', { key })}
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
        empty={<EmptyState icon={Flag} title={tc('console.features.none')} />}
      />
      <Dialog title={tc('console.features.add')} isOpen={adding} onOpenChange={setAdding}>
        {(close) => <AddForm onDone={close} />}
      </Dialog>
    </>
  );
}

function AddForm({ onDone }: { onDone: () => void }): ReactNode {
  const navigate = useNavigate();
  const { run, isBusy, problem, identity } = useChange();
  const [key, setKey] = useState('');
  const [description, setDescription] = useState('');
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const missing = !key.trim()
          ? 'console.features.missing.key'
          : !description.trim()
            ? 'console.features.missing.description'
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
                '/api/v1/staff/features',
                (body) => typeof body.id === 'string',
                { key: key.trim(), description: description.trim(), reason: reason.trim() },
              );
              return made.id;
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                setFault(firstProblem(refused));
                return false;
              }
              throw refused;
            }
          },
          () => tc('console.features.added', { key: key.trim() }),
        ).then((id) => {
          if (id) {
            onDone();
            void navigate(`${consoleBase}/features/${id}`);
          }
        });
      }}
    >
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <div className="field">
        <label className="field-label" htmlFor="feature-key">
          {tc('console.features.key')}
        </label>
        <p className="field-description" id="feature-key-hint">
          {tc('console.features.keyHint')}
        </p>
        <input
          id="feature-key"
          className="input"
          autoComplete="off"
          spellCheck={false}
          maxLength={60}
          aria-describedby="feature-key-hint"
          value={key}
          onChange={(event) => {
            setKey(event.target.value.toLowerCase());
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="feature-description">
          {tc('console.features.description')}
        </label>
        <p className="field-description" id="feature-description-hint">
          {tc('console.features.descriptionHint')}
        </p>
        <textarea
          id="feature-description"
          className="input"
          maxLength={500}
          rows={3}
          aria-describedby="feature-description-hint"
          value={description}
          onChange={(event) => {
            setDescription(event.target.value);
          }}
        />
      </div>
      <ReasonInput id="feature-add-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.features.add')}
        </Button>
      </div>
      {identity}
    </form>
  );
}
