import { parseDate, toZoned, today } from '@internationalized/date';
import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useParams } from 'react-router';

import { ApiError, apiAsk, apiSend } from '../../shared/api/client';
import { knownText, tc, type ConsoleMessageId } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { Dialog } from '../../shared/ui/dialog';
import { Flag } from '../../shared/ui/icons';
import { TextLink } from '../../shared/ui/link';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { Tabs } from '../../shared/ui/tabs';
import { Moment, useOwnTimeZone } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import {
  FEATURES_MANAGE,
  FeatureStatus,
  firstProblem,
  onOff,
  WhatAFlagDoes,
} from './features-page';
import {
  featureHistoryQuery,
  featureQuery,
  tenantsQuery,
  type FeatureEntry,
  type FeatureProfile,
  type FeatureRule,
} from './queries';
import { RecordHistory } from './record-history';
import { ConsoleUnread } from './refusal';
import { ReasonInput } from './register-form';
import { useChange } from './use-change';
import { useConsole } from './use-console';

/** One feature flag: what it is, its rules in the order they decide, and its history. */
export function FeaturePage(): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(FEATURES_MANAGE);
  const { data, error, refetch } = useQuery({ ...featureQuery(person, id), enabled: allowed });
  if (!allowed) {
    return (
      <ConsolePage title={tc('console.menu.features')}>
        <NotAllowed />
      </ConsolePage>
    );
  }
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    return (
      <ConsolePage title={tc('console.menu.features')}>
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      </ConsolePage>
    );
  }
  const { feature } = data;
  return (
    <ConsolePage
      title={tc('console.features.rowLabel', { key: feature.key })}
      actions={<Actions feature={feature} />}
    >
      <p>
        <TextLink to={`${consoleBase}/features`}>{tc('console.features.back')}</TextLink>
      </p>
      {!feature.read && <WhatAFlagDoes />}
      {feature.status === 'stopped' && (
        <InlineAlert tone="warning" title={tc('console.feature.status.stopped')}>
          {tc('console.feature.stoppedHint')}
        </InlineAlert>
      )}
      {feature.status === 'retired' && (
        <InlineAlert tone="info" title={tc('console.feature.status.retired')}>
          {tc('console.feature.retiredHint')}
        </InlineAlert>
      )}
      <Tabs
        label={tc('console.feature.sections')}
        items={[
          {
            id: 'rules',
            label: tc('console.features.rules'),
            content: <Rules profile={data} />,
          },
          {
            id: 'activity',
            label: tc('console.market.activity'),
            content: (
              <RecordHistory
                query={featureHistoryQuery(person, feature.id)}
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

type Step = 'description' | 'switch' | 'stop' | 'resume' | 'retire';

function Actions({ feature }: { feature: FeatureEntry }): ReactNode {
  const [open, setOpen] = useState<Step>();
  if (feature.status === 'retired') return null;
  const titles: Record<Step, string> = {
    description: tc('console.feature.changeDescription'),
    switch: tc(feature.enabled ? 'console.feature.switchOff' : 'console.feature.switchOn'),
    stop: tc('console.feature.stop'),
    resume: tc('console.feature.resume'),
    retire: tc('console.feature.retire'),
  };
  const steps: Step[] = [
    'description',
    'switch',
    feature.status === 'stopped' ? 'resume' : 'stop',
    'retire',
  ];
  return (
    <div className="cluster">
      {steps.map((step) => (
        <Button
          key={step}
          variant={step === 'retire' ? 'danger' : 'secondary'}
          onClick={() => {
            setOpen(step);
          }}
        >
          {titles[step]}
        </Button>
      ))}
      <Dialog
        title={open ? titles[open] : ''}
        isOpen={open !== undefined}
        onOpenChange={(isOpen) => {
          if (!isOpen) setOpen(undefined);
        }}
      >
        {(close) =>
          open && <ChangeForm feature={feature} step={open} title={titles[open]} onDone={close} />
        }
      </Dialog>
    </div>
  );
}

const hints: Partial<Record<Step, ConsoleMessageId>> = {
  switch: 'console.feature.switchHint',
  stop: 'console.feature.stopHint',
  resume: 'console.feature.resumeHint',
  retire: 'console.feature.retireHint',
};

function ChangeForm({
  feature,
  step,
  title,
  onDone,
}: {
  feature: FeatureEntry;
  step: Step;
  title: string;
  onDone: () => void;
}): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const [description, setDescription] = useState(feature.description);
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  const hint = hints[step];
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const missing =
          step === 'description' && !description.trim()
            ? 'console.features.missing.description'
            : !reason.trim()
              ? 'console.change.problems.reason'
              : undefined;
        if (missing) {
          setFault(tc(missing));
          return;
        }
        setFault(undefined);
        const change =
          step === 'description'
            ? { description: description.trim() }
            : step === 'switch'
              ? { enabled: !feature.enabled }
              : { status: step === 'resume' ? 'active' : step === 'stop' ? 'stopped' : 'retired' };
        void run(
          async () => {
            try {
              await apiSend('put', ['/api/v1/staff/features/{id}', feature.id], {
                version: feature.version,
                ...change,
                reason: reason.trim(),
              });
              return true;
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                setFault(firstProblem(refused));
                return false;
              }
              throw refused;
            }
          },
          () => tc('console.feature.changed', { key: feature.key }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      {hint && <p>{tc(hint)}</p>}
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      {step === 'description' && (
        <div className="field">
          <label className="field-label" htmlFor="feature-change-description">
            {tc('console.features.description')}
          </label>
          <p className="field-description" id="feature-change-description-hint">
            {tc('console.features.descriptionHint')}
          </p>
          <textarea
            id="feature-change-description"
            className="input"
            maxLength={500}
            rows={3}
            aria-describedby="feature-change-description-hint"
            value={description}
            onChange={(event) => {
              setDescription(event.target.value);
            }}
          />
        </div>
      )}
      <ReasonInput id="feature-change-reason" value={reason} onChange={setReason} />
      <div>
        <Button
          type="submit"
          variant={step === 'retire' ? 'danger' : 'primary'}
          isPending={isBusy}
          pendingLabel={tc('console.change.saving')}
        >
          {title}
        </Button>
      </div>
      {identity}
    </form>
  );
}

export function targetName(target: string): string {
  return knownText(`console.feature.target.${target}`) ?? tc('console.feature.target.other');
}

/** What one rule names: a workspace, a plan reference or a country code. */
function ruleWhich(rule: FeatureRule): string {
  return rule.tenantName ?? rule.planReference ?? rule.country ?? '–';
}

function Rules({ profile }: { profile: FeatureProfile }): ReactNode {
  const { feature, rules } = profile;
  const [adding, setAdding] = useState(false);
  const [removing, setRemoving] = useState<FeatureRule>();
  const retired = feature.status === 'retired';
  const columns: readonly Column<FeatureRule>[] = [
    {
      id: 'which',
      header: tc('console.feature.which'),
      role: 'identifier',
      cell: (rule) =>
        rule.tenantId ? (
          <TextLink to={`${consoleBase}/tenants/${rule.tenantId}`}>{rule.tenantName}</TextLink>
        ) : (
          <code>{ruleWhich(rule)}</code>
        ),
    },
    {
      id: 'target',
      header: tc('console.feature.appliesTo'),
      role: 'status',
      cell: ({ target }) => targetName(target),
    },
    {
      id: 'setting',
      header: tc('console.feature.setting'),
      role: 'value',
      cell: ({ enabled }) => onOff(enabled),
    },
    {
      id: 'from',
      header: tc('console.feature.from'),
      priority: true,
      cell: ({ effectiveFrom }) => <Moment at={effectiveFrom} />,
    },
  ];
  return (
    <section className="stack">
      <h2>{tc('console.feature.rulesTitle')}</h2>
      <p>{tc('console.feature.order')}</p>
      <DescriptionList
        items={[
          { label: tc('console.features.key'), value: <code>{feature.key}</code> },
          {
            label: tc('console.registers.status'),
            value: <FeatureStatus status={feature.status} />,
          },
          { label: tc('console.features.description'), value: feature.description },
          { label: tc('console.features.general'), value: onOff(feature.enabled) },
          {
            label: tc('console.features.read'),
            value: tc(feature.read ? 'console.features.readYes' : 'console.features.readNo'),
          },
          { label: tc('console.markets.updated'), value: <Moment at={feature.updatedAt} /> },
        ]}
      />
      {!retired && (
        <div>
          <Button
            onClick={() => {
              setAdding(true);
            }}
          >
            {tc('console.feature.addRule')}
          </Button>
        </div>
      )}
      <DataRegister
        label={tc('console.feature.rulesTitle')}
        rows={rules}
        rowKey={({ id }) => id}
        rowLabel={(rule) =>
          tc('console.feature.ruleLabel', {
            target: targetName(rule.target),
            which: ruleWhich(rule),
          })
        }
        columns={columns}
        {...(!retired && {
          action: (rule: FeatureRule) => (
            <Button
              variant="secondary"
              onClick={() => {
                setRemoving(rule);
              }}
            >
              {tc('console.feature.removeRule')}
            </Button>
          ),
        })}
        empty={<EmptyState icon={Flag} title={tc('console.feature.noRules')} />}
      />
      <Dialog title={tc('console.feature.addRule')} isOpen={adding} onOpenChange={setAdding}>
        {(close) => <RuleForm feature={feature} onDone={close} />}
      </Dialog>
      <Dialog
        title={
          removing ? tc('console.feature.removeRuleTitle', { which: ruleWhich(removing) }) : ''
        }
        isOpen={removing !== undefined}
        onOpenChange={(isOpen) => {
          if (!isOpen) setRemoving(undefined);
        }}
      >
        {(close) => removing && <RemoveForm feature={feature} rule={removing} onDone={close} />}
      </Dialog>
    </section>
  );
}

/** The first moment of a day in a time zone, as the API takes instants. */
function dayStart(date: string, timeZone: string): string | undefined {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(date)) return undefined;
  try {
    return toZoned(parseDate(date), timeZone).toDate().toISOString();
  } catch {
    return undefined;
  }
}

type Target = 'workspace' | 'plan' | 'country';

function RuleForm({ feature, onDone }: { feature: FeatureEntry; onDone: () => void }): ReactNode {
  const { person } = useConsole();
  const timeZone = useOwnTimeZone();
  const { run, isBusy, problem, identity } = useChange();
  const [target, setTarget] = useState<Target>('workspace');
  const [search, setSearch] = useState('');
  const [tenantId, setTenantId] = useState('');
  const [plan, setPlan] = useState('');
  const [country, setCountry] = useState('');
  const [enabled, setEnabled] = useState(false);
  const [later, setLater] = useState(false);
  const [day, setDay] = useState('');
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  const tomorrow = today(timeZone).add({ days: 1 }).toString();
  const { data: tenants } = useQuery({
    ...tenantsQuery(person, { search: search.trim(), state: '', sort: 'name', page: 1 }),
    enabled: target === 'workspace',
  });
  const choices = (tenants?.items ?? []).filter(({ state }) => state !== 'closed');
  const chosen = choices.some(({ id }) => id === tenantId) ? tenantId : '';
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const effectiveFrom = later ? dayStart(day, timeZone) : undefined;
        const missing =
          target === 'workspace' && !chosen
            ? 'console.feature.missing.workspace'
            : target === 'plan' && !plan.trim()
              ? 'console.feature.missing.plan'
              : target === 'country' && !country.trim()
                ? 'console.feature.missing.country'
                : later && !effectiveFrom
                  ? 'console.feature.missing.day'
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
              await apiAsk(
                'post',
                ['/api/v1/staff/features/{id}/rules', feature.id],
                (body) => typeof body.id === 'string',
                {
                  target,
                  tenantId: target === 'workspace' ? chosen : null,
                  planReference: target === 'plan' ? plan.trim() : null,
                  country: target === 'country' ? country.trim() : null,
                  enabled,
                  effectiveFrom: effectiveFrom ?? null,
                  reason: reason.trim(),
                },
              );
              return true;
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                setFault(firstProblem(refused));
                return false;
              }
              throw refused;
            }
          },
          () => tc('console.feature.ruleAdded', { key: feature.key }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <Choices
        name="feature-rule-target"
        label={tc('console.feature.appliesTo')}
        options={(['workspace', 'plan', 'country'] as const).map((one) => ({
          value: one,
          label: targetName(one),
        }))}
        value={target}
        onChange={setTarget}
      />
      {target === 'workspace' && (
        <>
          <div className="field">
            <label className="field-label" htmlFor="feature-rule-search">
              {tc('console.feature.workspaceSearch')}
            </label>
            <input
              id="feature-rule-search"
              className="input"
              type="search"
              autoComplete="off"
              value={search}
              onChange={(event) => {
                setSearch(event.target.value);
              }}
            />
          </div>
          <div className="field">
            <label className="field-label" htmlFor="feature-rule-workspace">
              {tc('console.feature.workspace')}
            </label>
            {tenants && choices.length === 0 ? (
              <p id="feature-rule-workspace">{tc('console.feature.noWorkspaces')}</p>
            ) : (
              <select
                id="feature-rule-workspace"
                className="select"
                value={chosen}
                onChange={(event) => {
                  setTenantId(event.target.value);
                }}
              >
                <option value="">{tc('console.feature.chooseWorkspace')}</option>
                {choices.map(({ id, name }) => (
                  <option key={id} value={id}>
                    {name}
                  </option>
                ))}
              </select>
            )}
          </div>
        </>
      )}
      {target === 'plan' && (
        <div className="field">
          <label className="field-label" htmlFor="feature-rule-plan">
            {tc('console.feature.planReference')}
          </label>
          <p className="field-description" id="feature-rule-plan-hint">
            {tc('console.feature.planHint')}
          </p>
          <input
            id="feature-rule-plan"
            className="input"
            autoComplete="off"
            spellCheck={false}
            maxLength={40}
            aria-describedby="feature-rule-plan-hint"
            value={plan}
            onChange={(event) => {
              setPlan(event.target.value.toLowerCase());
            }}
          />
        </div>
      )}
      {target === 'country' && (
        <div className="field">
          <label className="field-label" htmlFor="feature-rule-country">
            {tc('console.feature.countryCode')}
          </label>
          <p className="field-description" id="feature-rule-country-hint">
            {tc('console.feature.countryCodeHint')} {tc('console.feature.countryHint')}
          </p>
          <input
            id="feature-rule-country"
            className="input"
            autoComplete="off"
            spellCheck={false}
            maxLength={2}
            aria-describedby="feature-rule-country-hint"
            value={country}
            onChange={(event) => {
              setCountry(event.target.value.toUpperCase());
            }}
          />
        </div>
      )}
      <Choices
        name="feature-rule-enabled"
        label={tc('console.feature.setting')}
        options={[false, true].map((one) => ({ value: String(one), label: onOff(one) }))}
        value={String(enabled)}
        onChange={(value) => {
          setEnabled(value === 'true');
        }}
      />
      <Choices
        name="feature-rule-when"
        label={tc('console.feature.effective')}
        options={[false, true].map((one) => ({
          value: String(one),
          label: tc(one ? 'console.feature.fromDay' : 'console.feature.now'),
        }))}
        value={String(later)}
        onChange={(value) => {
          setLater(value === 'true');
        }}
      />
      {later && (
        <div className="field">
          <label className="field-label" htmlFor="feature-rule-day">
            {tc('console.feature.day')}
          </label>
          <input
            id="feature-rule-day"
            className="input"
            type="date"
            min={tomorrow}
            value={day}
            onChange={(event) => {
              setDay(event.target.value);
            }}
          />
        </div>
      )}
      <ReasonInput id="feature-rule-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.feature.addRule')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

function RemoveForm({
  feature,
  rule,
  onDone,
}: {
  feature: FeatureEntry;
  rule: FeatureRule;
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
          async () => {
            try {
              await apiSend(
                'post',
                ['/api/v1/staff/features/{id}/rules/{rule}/remove', feature.id, rule.id],
                { reason: reason.trim() },
              );
              return true;
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                setFault(firstProblem(refused));
                return false;
              }
              throw refused;
            }
          },
          () => tc('console.feature.ruleRemoved', { key: feature.key }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      <p>{tc('console.feature.removeHint')}</p>
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <ReasonInput id="feature-remove-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.feature.removeRule')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

/** One choice among a few, in the markup of the shared choice fields. */
function Choices<Value extends string>({
  name,
  label,
  options,
  value,
  onChange,
}: {
  name: string;
  label: string;
  options: readonly { value: Value; label: string }[];
  value: Value;
  onChange: (value: Value) => void;
}): ReactNode {
  return (
    <fieldset className="field fieldset">
      <legend className="field-label">{label}</legend>
      <div className="choice-list">
        {options.map((option) => (
          <div key={option.value} className="check-field">
            <input
              id={`${name}-${option.value}`}
              type="radio"
              className="radio"
              name={name}
              value={option.value}
              checked={value === option.value}
              onChange={() => {
                onChange(option.value);
              }}
            />
            <label htmlFor={`${name}-${option.value}`}>{option.label}</label>
          </div>
        ))}
      </div>
    </fieldset>
  );
}
