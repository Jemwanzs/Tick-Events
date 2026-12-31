import { useQuery } from '@tanstack/react-query';
import { useId, useState, type ReactNode } from 'react';
import { useNavigate } from 'react-router';

import { ApiError, apiAsk, apiSend } from '../../shared/api/client';
import { t } from '../../shared/i18n';
import { knownText, tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { FilterBar } from '../../shared/register/filter-bar';
import { Pagination } from '../../shared/register/pagination';
import { Button } from '../../shared/ui/button';
import { Dialog } from '../../shared/ui/dialog';
import { DescriptionList } from '../../shared/ui/description-list';
import { Ellipsis, Shield } from '../../shared/ui/icons';
import { ActionMenu } from '../../shared/ui/menu';
import { TextLink } from '../../shared/ui/link';
import { StatusBadge, type StatusTone } from '../../shared/ui/status-badge';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { Tabs } from '../../shared/ui/tabs';
import { Moment } from '../account/security/moment';
import { Waiting } from '../account/security/waiting';
import { Choices, WorkspacePicker } from './choice-fields';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import {
  applicableQuery,
  CASE_PAGE,
  verificationCasesQuery,
  type CaseEntry,
  type CaseFilter,
  verificationHistoryQuery,
  verificationQuery,
  type Circumstances,
  type OrganizerTypeEntry,
  type RequirementEntry,
} from './queries';
import { RecordHistory } from './record-history';
import { ConsoleUnread } from './refusal';
import { ReasonInput } from './register-form';
import { useChange } from './use-change';
import { useConsole } from './use-console';

/** Reading organizer types and requirements, and reviewing cases (D-327, D-328). */
export const VERIFICATION_REVIEW = 'platform.verification.review';
/** Changing types and requirements, and verifying or rejecting cases. */
export const VERIFICATION_APPROVE = 'platform.verification.approve';

const GROUPS = ['individual', 'business', 'agency', 'organization'] as const;
const EVIDENCE = ['document', 'detail', 'statement'] as const;
const APPLIES_TO = ['all_events', 'paid_events'] as const;
type Status = 'active' | 'retired';

/** Every status a case can show; `expired` is a verified case past its expiry (D-328). */
export const CASE_STATUSES = [
  'not_required',
  'not_submitted',
  'pending_review',
  'under_review',
  'information_required',
  'verified',
  'rejected',
  'expired',
] as const;

const CASE_TONES: Record<string, StatusTone> = {
  not_required: 'neutral',
  not_submitted: 'neutral',
  pending_review: 'info',
  under_review: 'info',
  information_required: 'warning',
  verified: 'success',
  rejected: 'error',
  expired: 'warning',
};

/** A case's status in words, never by colour alone. A newer API may know one this page does not. */
export function CaseStatus({ status }: { status: string }): ReactNode {
  return (
    <StatusBadge tone={CASE_TONES[status] ?? 'neutral'}>
      {knownText(`console.verificationCase.status.${status}`) ??
        tc('console.verification.status.other')}
    </StatusBadge>
  );
}

/** How a case is named to people: V-12. */
export function caseName(number: number): string {
  return tc('console.verificationCase.name', { number: String(number) });
}

function groupName(group: string): string {
  return knownText(`console.verification.group.${group}`) ?? group;
}

function evidenceName(evidence: string): string {
  return knownText(`console.verification.evidence.${evidence}`) ?? evidence;
}

function appliesToName(appliesTo: string): string {
  return knownText(`console.verification.appliesTo.${appliesTo}`) ?? appliesTo;
}

/** Active or retired, in words and never by colour alone. */
function ConfigurationStatus({ status }: { status: string }): ReactNode {
  return (
    <StatusBadge tone={status === 'active' ? 'success' : 'neutral'}>
      {knownText(`console.verification.status.${status}`) ??
        tc('console.verification.status.other')}
    </StatusBadge>
  );
}

/** Who a requirement is asked of, in one line. */
export function askedOf(requirement: RequirementEntry): string {
  return tc('console.verification.askedOf', {
    type: requirement.organizerTypeName ?? tc('console.verification.everyType'),
    country: requirement.country ?? tc('console.verification.everyCountry'),
    plan: requirement.planReference ?? tc('console.verification.everyPlan'),
    events: appliesToName(requirement.appliesTo),
  });
}

/** A refusal of one field, in words. */
export function fieldProblem(refused: ApiError): string {
  const [first] = refused.fields;
  const field = first?.field ?? '';
  const code = first?.code ?? '';
  return (
    knownText(`console.verificationCase.problems.${field}.${code}`) ??
    knownText(`console.verification.problems.${field}.${code}`) ??
    knownText(`console.registers.problems.${code}`) ??
    tc('console.change.problems.NOT_VALID')
  );
}

/**
 * Runs a request whose refused fields are shown in the form, not as a failure. `describe`
 * puts a refusal in words; by default as verification does.
 */
export async function orFault(
  request: () => Promise<unknown>,
  setFault: (fault: string) => void,
  describe: (refused: ApiError) => string = fieldProblem,
): Promise<boolean> {
  try {
    await request();
    return true;
  } catch (refused) {
    if (refused instanceof ApiError && refused.fields.length > 0) {
      setFault(describe(refused));
      return false;
    }
    throw refused;
  }
}

export function VerificationPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.menu.verification')} lead={tc('console.verification.lead')}>
      {may(VERIFICATION_REVIEW) ? <Setup /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Setup(): ReactNode {
  const { person, may } = useConsole();
  const { data, error, refetch } = useQuery(verificationQuery(person));
  const canChange = may(VERIFICATION_APPROVE);
  return (
    <>
      <InlineAlert tone="info" title={tc('console.verification.notRegulatory')}>
        {tc('console.verification.notRegulatoryHint')}
      </InlineAlert>
      {!data ? (
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      ) : (
        <Tabs
          label={tc('console.verification.sections')}
          items={[
            {
              id: 'cases',
              label: tc('console.verificationCase.cases'),
              content: <Cases types={data.types} />,
            },
            {
              id: 'types',
              label: tc('console.verification.types'),
              content: <Types types={data.types} canChange={canChange} />,
            },
            {
              id: 'requirements',
              label: tc('console.verification.requirements'),
              content: (
                <Requirements
                  requirements={data.requirements}
                  types={data.types}
                  canChange={canChange}
                />
              ),
            },
            {
              id: 'check',
              label: tc('console.verification.check'),
              content: <Check types={data.types} />,
            },
          ]}
        />
      )}
    </>
  );
}

/** A type's or requirement's facts, then what was done to it. */
function Details({
  id,
  facts,
  onDone,
}: {
  id: string;
  facts: readonly { label: string; value: ReactNode }[];
  onDone: () => void;
}): ReactNode {
  const { person } = useConsole();
  return (
    <div className="stack">
      <DescriptionList items={facts} />
      <RecordHistory
        query={verificationHistoryQuery(person, id)}
        title={tc('console.market.activity')}
        empty={tc('console.market.activityNone')}
      />
      {/* Something to reach with the keyboard, so a long body scrolls to it. */}
      <div>
        <Button variant="secondary" onClick={onDone}>
          {t('actions.close')}
        </Button>
      </div>
    </div>
  );
}

/** The menu of one row: its details, and the change staff may make to it. */
function RowMenu({
  name,
  change,
  onAction,
}: {
  name: string;
  change?: 'change' | 'retire';
  onAction: (step: 'details' | 'change' | 'retire') => void;
}): ReactNode {
  return (
    <ActionMenu
      label={tc('console.verification.actionsFor', { name })}
      icon={Ellipsis}
      hideLabel
      actions={[
        { id: 'details', label: tc('console.verification.details') },
        ...(change
          ? [
              {
                id: change,
                label: tc(`console.verification.${change}`),
                isDanger: change === 'retire',
              },
            ]
          : []),
      ]}
      onAction={(id) => {
        onAction(id === 'change' || id === 'retire' ? id : 'details');
      }}
    />
  );
}

function Types({
  types,
  canChange,
}: {
  types: readonly OrganizerTypeEntry[];
  canChange: boolean;
}): ReactNode {
  const [adding, setAdding] = useState(false);
  const [open, setOpen] = useState<{ step: 'details' | 'change'; type: OrganizerTypeEntry }>();
  const columns: readonly Column<OrganizerTypeEntry>[] = [
    {
      id: 'name',
      header: tc('console.verification.name'),
      role: 'identifier',
      cell: ({ name, key }) => (
        <span className="stack">
          <strong>{name}</strong>
          <code>{key}</code>
        </span>
      ),
    },
    {
      id: 'status',
      header: tc('console.registers.status'),
      role: 'status',
      cell: ({ status }) => <ConfigurationStatus status={status} />,
    },
    {
      id: 'group',
      header: tc('console.verification.group'),
      cell: ({ group }) => groupName(group),
    },
    {
      id: 'description',
      header: tc('console.verification.description'),
      priority: true,
      cell: ({ description }) => description,
    },
    {
      id: 'requirements',
      header: tc('console.verification.namedBy'),
      cell: ({ requirements }) => requirements,
    },
    {
      id: 'updated',
      header: tc('console.markets.updated'),
      cell: ({ updatedAt }) => <Moment at={updatedAt} />,
    },
  ];
  return (
    <section className="stack">
      <p>{tc('console.verification.typesLead')}</p>
      {canChange && (
        <div>
          <Button
            onClick={() => {
              setAdding(true);
            }}
          >
            {tc('console.verification.addType')}
          </Button>
        </div>
      )}
      <DataRegister
        label={tc('console.verification.types')}
        rows={types}
        rowKey={({ id }) => id}
        rowLabel={({ name }) => name}
        columns={columns}
        action={(type) => (
          <RowMenu
            name={type.name}
            {...(canChange ? { change: 'change' as const } : {})}
            onAction={(step) => {
              setOpen({ step: step === 'change' ? 'change' : 'details', type });
            }}
          />
        )}
        empty={<EmptyState icon={Shield} title={tc('console.verification.noTypes')} />}
      />
      <Dialog title={tc('console.verification.addType')} isOpen={adding} onOpenChange={setAdding}>
        {(close) => <TypeForm onDone={close} />}
      </Dialog>
      <Dialog
        title={
          !open
            ? ''
            : open.step === 'change'
              ? tc('console.verification.changeType', { name: open.type.name })
              : open.type.name
        }
        isOpen={open !== undefined}
        onOpenChange={(isOpen) => {
          if (!isOpen) setOpen(undefined);
        }}
      >
        {(close) =>
          open &&
          (open.step === 'change' ? (
            <TypeForm type={open.type} onDone={close} />
          ) : (
            <Details
              onDone={close}
              id={open.type.id}
              facts={[
                { label: tc('console.verification.key'), value: <code>{open.type.key}</code> },
                { label: tc('console.verification.group'), value: groupName(open.type.group) },
                {
                  label: tc('console.registers.status'),
                  value: <ConfigurationStatus status={open.type.status} />,
                },
                { label: tc('console.verification.description'), value: open.type.description },
                { label: tc('console.verification.namedBy'), value: open.type.requirements },
              ]}
            />
          ))
        }
      </Dialog>
    </section>
  );
}

/** Adds a type, or changes one when given. Only what changed is sent. */
function TypeForm({ type, onDone }: { type?: OrganizerTypeEntry; onDone: () => void }): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const [key, setKey] = useState('');
  const [name, setName] = useState(type?.name ?? '');
  const [description, setDescription] = useState(type?.description ?? '');
  const [group, setGroup] = useState<string>(type?.group ?? '');
  const [status, setStatus] = useState<Status>(type?.status === 'retired' ? 'retired' : 'active');
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  const label = tc(type ? 'console.verification.saveType' : 'console.verification.addType');
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const missing =
          !type && !key.trim()
            ? 'console.verification.missing.key'
            : !name.trim()
              ? 'console.verification.missing.name'
              : !description.trim()
                ? 'console.verification.missing.description'
                : !group
                  ? 'console.verification.missing.group'
                  : !reason.trim()
                    ? 'console.change.problems.reason'
                    : undefined;
        if (missing) {
          setFault(tc(missing));
          return;
        }
        setFault(undefined);
        void run(
          () =>
            orFault(async () => {
              if (type) {
                const changed = (now: string, before: string) => (now === before ? null : now);
                await apiSend('put', ['/api/v1/staff/verification/organizer-types/{id}', type.id], {
                  version: type.version,
                  name: changed(name.trim(), type.name),
                  description: changed(description.trim(), type.description),
                  group: changed(group, type.group),
                  status: changed(status, type.status),
                  reason: reason.trim(),
                });
              } else {
                await apiAsk(
                  'post',
                  '/api/v1/staff/verification/organizer-types',
                  (body) => typeof body.id === 'string',
                  {
                    key: key.trim(),
                    name: name.trim(),
                    description: description.trim(),
                    group,
                    reason: reason.trim(),
                  },
                );
              }
            }, setFault),
          () =>
            tc(type ? 'console.verification.typeSaved' : 'console.verification.typeAdded', {
              name: name.trim(),
            }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      {!type && (
        <div className="field">
          <label className="field-label" htmlFor="type-key">
            {tc('console.verification.key')}
          </label>
          <p className="field-description" id="type-key-hint">
            {tc('console.verification.keyHint')}
          </p>
          <input
            id="type-key"
            className="input"
            autoComplete="off"
            spellCheck={false}
            maxLength={60}
            aria-describedby="type-key-hint"
            value={key}
            onChange={(event) => {
              setKey(event.target.value.toLowerCase());
            }}
          />
        </div>
      )}
      <div className="field">
        <label className="field-label" htmlFor="type-name">
          {tc('console.verification.name')}
        </label>
        <input
          id="type-name"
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
        <label className="field-label" htmlFor="type-description">
          {tc('console.verification.description')}
        </label>
        <textarea
          id="type-description"
          className="input"
          maxLength={500}
          rows={3}
          value={description}
          onChange={(event) => {
            setDescription(event.target.value);
          }}
        />
      </div>
      <Choices
        name="type-group"
        label={tc('console.verification.group')}
        options={GROUPS.map((one) => ({ value: one, label: groupName(one) }))}
        value={group}
        onChange={setGroup}
      />
      {type && (
        <Choices
          name="type-status"
          label={tc('console.registers.status')}
          options={(['active', 'retired'] as const).map((one) => ({
            value: one,
            label: tc(`console.verification.status.${one}`),
          }))}
          value={status}
          onChange={setStatus}
        />
      )}
      <ReasonInput id="type-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {label}
        </Button>
      </div>
      {identity}
    </form>
  );
}

function Requirements({
  requirements,
  types,
  canChange,
}: {
  requirements: readonly RequirementEntry[];
  types: readonly OrganizerTypeEntry[];
  canChange: boolean;
}): ReactNode {
  const [adding, setAdding] = useState(false);
  const [open, setOpen] = useState<{
    step: 'details' | 'retire';
    requirement: RequirementEntry;
  }>();
  const columns: readonly Column<RequirementEntry>[] = [
    {
      id: 'name',
      header: tc('console.verification.name'),
      role: 'identifier',
      cell: ({ name, key }) => (
        <span className="stack">
          <strong>{name}</strong>
          <code>{key}</code>
        </span>
      ),
    },
    {
      id: 'status',
      header: tc('console.registers.status'),
      role: 'status',
      cell: ({ status }) => <ConfigurationStatus status={status} />,
    },
    {
      id: 'asked',
      header: tc('console.verification.askedOfHeader'),
      priority: true,
      cell: askedOf,
    },
    {
      id: 'evidence',
      header: tc('console.verification.evidence'),
      cell: ({ evidence }) => evidenceName(evidence),
    },
    {
      id: 'description',
      header: tc('console.verification.checked'),
      cell: ({ description }) => description,
    },
    {
      id: 'added',
      header: tc('console.verification.added'),
      cell: ({ createdAt }) => <Moment at={createdAt} />,
    },
  ];
  return (
    <section className="stack">
      <p>{tc('console.verification.requirementsLead')}</p>
      {canChange && (
        <div>
          <Button
            onClick={() => {
              setAdding(true);
            }}
          >
            {tc('console.verification.addRequirement')}
          </Button>
        </div>
      )}
      <DataRegister
        label={tc('console.verification.requirements')}
        rows={requirements}
        rowKey={({ id }) => id}
        rowLabel={({ name }) => name}
        columns={columns}
        action={(requirement) => (
          <RowMenu
            name={requirement.name}
            {...(canChange && requirement.status === 'active' ? { change: 'retire' as const } : {})}
            onAction={(step) => {
              setOpen({ step: step === 'retire' ? 'retire' : 'details', requirement });
            }}
          />
        )}
        empty={<EmptyState icon={Shield} title={tc('console.verification.noRequirements')} />}
      />
      <Dialog
        title={tc('console.verification.addRequirement')}
        isOpen={adding}
        onOpenChange={setAdding}
      >
        {(close) => <RequirementForm types={types} onDone={close} />}
      </Dialog>
      <Dialog
        title={
          !open
            ? ''
            : open.step === 'retire'
              ? tc('console.verification.retireTitle', { name: open.requirement.name })
              : open.requirement.name
        }
        isOpen={open !== undefined}
        onOpenChange={(isOpen) => {
          if (!isOpen) setOpen(undefined);
        }}
      >
        {(close) =>
          open &&
          (open.step === 'retire' ? (
            <RetireForm requirement={open.requirement} onDone={close} />
          ) : (
            <Details
              onDone={close}
              id={open.requirement.id}
              facts={[
                {
                  label: tc('console.verification.key'),
                  value: <code>{open.requirement.key}</code>,
                },
                {
                  label: tc('console.registers.status'),
                  value: <ConfigurationStatus status={open.requirement.status} />,
                },
                {
                  label: tc('console.verification.askedOfHeader'),
                  value: askedOf(open.requirement),
                },
                {
                  label: tc('console.verification.evidence'),
                  value: evidenceName(open.requirement.evidence),
                },
                {
                  label: tc('console.verification.checked'),
                  value: open.requirement.description,
                },
                {
                  label: tc('console.verification.added'),
                  value: <Moment at={open.requirement.createdAt} />,
                },
                ...(open.requirement.retiredAt
                  ? [
                      {
                        label: tc('console.verification.retiredAt'),
                        value: <Moment at={open.requirement.retiredAt} />,
                      },
                    ]
                  : []),
              ]}
            />
          ))
        }
      </Dialog>
    </section>
  );
}

function RequirementForm({
  types,
  onDone,
}: {
  types: readonly OrganizerTypeEntry[];
  onDone: () => void;
}): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const [key, setKey] = useState('');
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
  const [evidence, setEvidence] = useState('');
  const [organizerType, setOrganizerType] = useState('');
  const [country, setCountry] = useState('');
  const [plan, setPlan] = useState('');
  const [appliesTo, setAppliesTo] = useState('');
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const missing = !key.trim()
          ? 'console.verification.missing.key'
          : !name.trim()
            ? 'console.verification.missing.name'
            : !description.trim()
              ? 'console.verification.missing.checked'
              : !evidence
                ? 'console.verification.missing.evidence'
                : !appliesTo
                  ? 'console.verification.missing.appliesTo'
                  : !reason.trim()
                    ? 'console.change.problems.reason'
                    : undefined;
        if (missing) {
          setFault(tc(missing));
          return;
        }
        setFault(undefined);
        void run(
          () =>
            orFault(
              () =>
                apiAsk(
                  'post',
                  '/api/v1/staff/verification/requirements',
                  (body) => typeof body.id === 'string',
                  {
                    key: key.trim(),
                    name: name.trim(),
                    description: description.trim(),
                    evidence,
                    organizerTypeId: organizerType || null,
                    country: country.trim() || null,
                    planReference: plan.trim() || null,
                    appliesTo,
                    reason: reason.trim(),
                  },
                ),
              setFault,
            ),
          () => tc('console.verification.requirementAdded', { name: name.trim() }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <InlineAlert tone="info" title={tc('console.verification.neverChanges')}>
        {tc('console.verification.neverChangesHint')}
      </InlineAlert>
      <div className="field">
        <label className="field-label" htmlFor="requirement-key">
          {tc('console.verification.key')}
        </label>
        <p className="field-description" id="requirement-key-hint">
          {tc('console.verification.keyHint')}
        </p>
        <input
          id="requirement-key"
          className="input"
          autoComplete="off"
          spellCheck={false}
          maxLength={60}
          aria-describedby="requirement-key-hint"
          value={key}
          onChange={(event) => {
            setKey(event.target.value.toLowerCase());
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="requirement-name">
          {tc('console.verification.name')}
        </label>
        <input
          id="requirement-name"
          className="input"
          autoComplete="off"
          maxLength={120}
          value={name}
          onChange={(event) => {
            setName(event.target.value);
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="requirement-description">
          {tc('console.verification.checked')}
        </label>
        <p className="field-description" id="requirement-description-hint">
          {tc('console.verification.checkedHint')}
        </p>
        <textarea
          id="requirement-description"
          className="input"
          maxLength={1000}
          rows={4}
          aria-describedby="requirement-description-hint"
          value={description}
          onChange={(event) => {
            setDescription(event.target.value);
          }}
        />
      </div>
      <Choices
        name="requirement-evidence"
        label={tc('console.verification.evidence')}
        options={EVIDENCE.map((one) => ({ value: one, label: evidenceName(one) }))}
        value={evidence}
        onChange={setEvidence}
      />
      <TypeSelect
        id="requirement-type"
        types={types.filter(({ status }) => status === 'active')}
        empty={tc('console.verification.everyType')}
        value={organizerType}
        onChange={setOrganizerType}
      />
      <CountryInput id="requirement-country" value={country} onChange={setCountry} />
      <PlanInput id="requirement-plan" value={plan} onChange={setPlan} />
      <Choices
        name="requirement-applies"
        label={tc('console.verification.appliesToLabel')}
        options={APPLIES_TO.map((one) => ({ value: one, label: appliesToName(one) }))}
        value={appliesTo}
        onChange={setAppliesTo}
      />
      <ReasonInput id="requirement-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.verification.addRequirement')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

function TypeSelect({
  id,
  types,
  empty,
  value,
  onChange,
}: {
  id: string;
  types: readonly OrganizerTypeEntry[];
  empty: string;
  value: string;
  onChange: (value: string) => void;
}): ReactNode {
  return (
    <div className="field">
      <label className="field-label" htmlFor={id}>
        {tc('console.verification.organizerType')}
      </label>
      <select
        id={id}
        className="select"
        value={value}
        onChange={(event) => {
          onChange(event.target.value);
        }}
      >
        <option value="">{empty}</option>
        {types.map((type) => (
          <option key={type.id} value={type.id}>
            {tc('console.verification.typeOption', {
              name: type.name,
              group: groupName(type.group),
            })}
          </option>
        ))}
      </select>
    </div>
  );
}

function CountryInput({
  id,
  value,
  onChange,
}: {
  id: string;
  value: string;
  onChange: (value: string) => void;
}): ReactNode {
  return (
    <div className="field">
      <label className="field-label" htmlFor={id}>
        {tc('console.feature.countryCode')}
      </label>
      <p className="field-description" id={`${id}-hint`}>
        {tc('console.verification.countryHint')}
      </p>
      <input
        id={id}
        className="input"
        autoComplete="off"
        spellCheck={false}
        maxLength={2}
        aria-describedby={`${id}-hint`}
        value={value}
        onChange={(event) => {
          onChange(event.target.value.toUpperCase());
        }}
      />
    </div>
  );
}

function PlanInput({
  id,
  value,
  onChange,
}: {
  id: string;
  value: string;
  onChange: (value: string) => void;
}): ReactNode {
  return (
    <div className="field">
      <label className="field-label" htmlFor={id}>
        {tc('console.feature.planReference')}
      </label>
      <p className="field-description" id={`${id}-hint`}>
        {tc('console.verification.planHint')}
      </p>
      <input
        id={id}
        className="input"
        autoComplete="off"
        spellCheck={false}
        maxLength={40}
        aria-describedby={`${id}-hint`}
        value={value}
        onChange={(event) => {
          onChange(event.target.value.toLowerCase());
        }}
      />
    </div>
  );
}

function RetireForm({
  requirement,
  onDone,
}: {
  requirement: RequirementEntry;
  onDone: () => void;
}): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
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
          () =>
            orFault(
              () =>
                apiSend(
                  'post',
                  ['/api/v1/staff/verification/requirements/{id}/retire', requirement.id],
                  { reason: reason.trim() },
                ),
              setFault,
            ),
          () => tc('console.verification.retired', { name: requirement.name }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <p>{tc('console.verification.retireHint')}</p>
      <ReasonInput id="requirement-retire-reason" value={reason} onChange={setReason} />
      <div>
        <Button
          type="submit"
          variant="danger"
          isPending={isBusy}
          pendingLabel={tc('console.change.saving')}
        >
          {tc('console.verification.retire')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

/** Shows what an organizer in given circumstances would be asked for. */
function Check({ types }: { types: readonly OrganizerTypeEntry[] }): ReactNode {
  const { person } = useConsole();
  const [circumstances, setCircumstances] = useState<Circumstances>({
    organizerType: '',
    country: '',
    planReference: '',
    sellsTickets: false,
  });
  const [asked, setAsked] = useState<Circumstances>();
  const { data, error, refetch } = useQuery({
    ...applicableQuery(person, asked ?? circumstances),
    enabled: asked !== undefined,
  });
  const set = (change: Partial<Circumstances>) => {
    setCircumstances((now) => ({ ...now, ...change }));
  };
  return (
    <section className="stack measure">
      <p>{tc('console.verification.checkLead')}</p>
      <form
        className="form"
        noValidate
        onSubmit={(event) => {
          event.preventDefault();
          if (circumstances.organizerType) setAsked(circumstances);
        }}
      >
        <TypeSelect
          id="check-type"
          types={types}
          empty={tc('console.verification.chooseType')}
          value={circumstances.organizerType}
          onChange={(organizerType) => {
            set({ organizerType });
          }}
        />
        <CountryInput
          id="check-country"
          value={circumstances.country}
          onChange={(country) => {
            set({ country });
          }}
        />
        <PlanInput
          id="check-plan"
          value={circumstances.planReference}
          onChange={(planReference) => {
            set({ planReference });
          }}
        />
        <div className="check-field">
          <input
            id="check-sells"
            type="checkbox"
            className="checkbox"
            checked={circumstances.sellsTickets}
            onChange={(event) => {
              set({ sellsTickets: event.target.checked });
            }}
          />
          <label htmlFor="check-sells">{tc('console.verification.sellsTickets')}</label>
        </div>
        <div>
          <Button type="submit" isDisabled={!circumstances.organizerType}>
            {tc('console.verification.checkButton')}
          </Button>
        </div>
      </form>
      {asked &&
        (!data ? (
          <Waiting
            error={error}
            onRetry={() => {
              void refetch();
            }}
          />
        ) : data.items.length === 0 ? (
          <p role="status">{tc('console.verification.nothingAsked')}</p>
        ) : (
          <div className="stack" role="status">
            <p>{tc('console.verification.askedFor', { count: data.items.length })}</p>
            <ul>
              {data.items.map((requirement) => (
                <li key={requirement.id}>
                  {tc('console.verification.askedItem', {
                    name: requirement.name,
                    evidence: evidenceName(requirement.evidence),
                  })}
                </li>
              ))}
            </ul>
          </div>
        ))}
    </section>
  );
}

const everyCase: CaseFilter = { status: '', assigned: '', page: 1 };

/** The queue of cases, newest activity first, with who reviews each. */
function Cases({ types }: { types: readonly OrganizerTypeEntry[] }): ReactNode {
  const { person } = useConsole();
  const id = useId();
  const [filter, setFilter] = useState(everyCase);
  const [opening, setOpening] = useState(false);
  const { data, error, refetch } = useQuery(verificationCasesQuery(person, filter));
  const active = [filter.status, filter.assigned].filter(Boolean).length;
  // Any other filter starts again at the first page.
  const change = (next: Partial<CaseFilter>) => {
    setFilter({ ...filter, page: 1, ...next });
  };
  const columns: readonly Column<CaseEntry>[] = [
    {
      id: 'case',
      header: tc('console.verificationCase.case'),
      role: 'identifier',
      // The workspace goes with the number, so a phone shows whose case it is.
      cell: (one) => (
        <span className="stack">
          <TextLink to={`${consoleBase}/verification/cases/${one.id}`}>
            {caseName(one.number)}
          </TextLink>
          <span>{one.tenantName}</span>
        </span>
      ),
    },
    {
      id: 'status',
      header: tc('console.registers.status'),
      role: 'status',
      cell: ({ status }) => <CaseStatus status={status} />,
    },
    {
      id: 'type',
      header: tc('console.verification.organizerType'),
      priority: true,
      cell: ({ organizerTypeName }) => organizerTypeName,
    },
    {
      id: 'submitted',
      header: tc('console.verificationCase.submitted'),
      cell: ({ submittedAt }) =>
        submittedAt ? <Moment at={submittedAt} /> : tc('console.verificationCase.notYet'),
    },
    {
      id: 'reviewer',
      header: tc('console.verificationCase.reviewer'),
      cell: ({ assignedName }) => assignedName ?? tc('console.verificationCase.nobody'),
    },
  ];
  return (
    <section className="stack">
      <p>{tc('console.verificationCase.casesLead')}</p>
      <div>
        <Button
          onClick={() => {
            setOpening(true);
          }}
        >
          {tc('console.verificationCase.open')}
        </Button>
      </div>
      <FilterBar
        activeCount={active}
        onClear={() => {
          setFilter(everyCase);
        }}
      >
        <div className="field">
          <label className="field-label" htmlFor={`${id}-status`}>
            {tc('console.registers.status')}
          </label>
          <select
            id={`${id}-status`}
            className="select"
            value={filter.status}
            onChange={(event) => {
              change({ status: event.target.value });
            }}
          >
            <option value="">{tc('console.verificationCase.anyStatus')}</option>
            {CASE_STATUSES.map((status) => (
              <option key={status} value={status}>
                {tc(`console.verificationCase.status.${status}`)}
              </option>
            ))}
          </select>
        </div>
        <div className="field">
          <label className="field-label" htmlFor={`${id}-assigned`}>
            {tc('console.verificationCase.reviewer')}
          </label>
          <select
            id={`${id}-assigned`}
            className="select"
            value={filter.assigned}
            onChange={(event) => {
              const assigned = event.target.value;
              change({ assigned: assigned === 'me' || assigned === 'nobody' ? assigned : '' });
            }}
          >
            <option value="">{tc('console.verificationCase.anyone')}</option>
            <option value="me">{tc('console.verificationCase.me')}</option>
            <option value="nobody">{tc('console.verificationCase.nobody')}</option>
          </select>
        </div>
      </FilterBar>
      <DataRegister
        label={tc('console.verificationCase.cases')}
        rows={data?.items ?? []}
        rowKey={(one) => one.id}
        rowLabel={(one) => caseName(one.number)}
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
        empty={
          <EmptyState
            icon={Shield}
            title={tc(
              active > 0 ? 'console.verificationCase.noneFound' : 'console.verificationCase.none',
            )}
          />
        }
      />
      {data && data.total > CASE_PAGE && (
        <Pagination
          page={filter.page}
          pageSize={CASE_PAGE}
          total={data.total}
          onPageChange={(page) => {
            setFilter({ ...filter, page });
          }}
        />
      )}
      <Dialog
        title={tc('console.verificationCase.open')}
        isOpen={opening}
        onOpenChange={setOpening}
      >
        {(close) => (
          <OpenCaseForm types={types.filter(({ status }) => status === 'active')} onDone={close} />
        )}
      </Dialog>
    </section>
  );
}

/**
 * Opens a case for a workspace. What applies is worked out by the API from the
 * circumstances given here, and kept with the case.
 */
function OpenCaseForm({
  types,
  onDone,
}: {
  types: readonly OrganizerTypeEntry[];
  onDone: () => void;
}): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const navigate = useNavigate();
  const [tenant, setTenant] = useState('');
  const [organizerType, setOrganizerType] = useState('');
  const [country, setCountry] = useState('');
  const [plan, setPlan] = useState('');
  const [sellsTickets, setSellsTickets] = useState(false);
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const missing = !tenant
          ? 'console.verificationCase.missing.workspace'
          : !organizerType
            ? 'console.verificationCase.missing.type'
            : !country.trim()
              ? 'console.verificationCase.missing.country'
              : !reason.trim()
                ? 'console.change.problems.reason'
                : undefined;
        if (missing) {
          setFault(tc(missing));
          return;
        }
        setFault(undefined);
        const opened = { id: '' };
        void run(
          () =>
            orFault(async () => {
              const made = await apiAsk(
                'post',
                '/api/v1/staff/verification/cases',
                (answer) => typeof answer.id === 'string',
                {
                  tenantId: tenant,
                  organizerTypeId: organizerType,
                  country: country.trim(),
                  planReference: plan.trim() || null,
                  sellsTickets,
                  reason: reason.trim(),
                },
              );
              opened.id = made.id;
            }, setFault),
          () => tc('console.verificationCase.opened'),
        ).then((done) => {
          if (!done) return;
          onDone();
          void navigate(`${consoleBase}/verification/cases/${opened.id}`);
        });
      }}
    >
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <WorkspacePicker id="case-workspace" value={tenant} onChange={setTenant} />
      <TypeSelect
        id="case-type"
        types={types}
        empty={tc('console.verification.chooseType')}
        value={organizerType}
        onChange={setOrganizerType}
      />
      <CountryInput id="case-country" value={country} onChange={setCountry} />
      <PlanInput id="case-plan" value={plan} onChange={setPlan} />
      <div className="check-field">
        <input
          id="case-sells"
          type="checkbox"
          className="checkbox"
          checked={sellsTickets}
          onChange={(event) => {
            setSellsTickets(event.target.checked);
          }}
        />
        <label htmlFor="case-sells">{tc('console.verification.sellsTickets')}</label>
      </div>
      <ReasonInput id="case-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.verificationCase.open')}
        </Button>
      </div>
      {identity}
    </form>
  );
}
