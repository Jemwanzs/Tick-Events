import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useNavigate, useParams } from 'react-router';

import { ApiError, apiAsk, apiSend } from '../../shared/api/client';
import { knownText, tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { Dialog } from '../../shared/ui/dialog';
import { TextLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { Tabs } from '../../shared/ui/tabs';
import { Moment } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import {
  categoryName,
  codesIn,
  environmentName,
  INTEGRATIONS_PERMISSION,
  IntegrationStatus,
  NothingConnectedYet,
  SettingsFields,
} from './integrations-page';
import {
  integrationHistoryQuery,
  integrationQuery,
  type IntegrationEntry,
  type IntegrationProfile,
} from './queries';
import { RecordHistory } from './record-history';
import { ConsoleUnread } from './refusal';
import { ReasonInput } from './register-form';
import { useChange } from './use-change';
import { useConsole } from './use-console';
import { currencyName, regionName } from './words';

/** One provider: its details, its credentials named without values, and what was done to it. */
export function IntegrationPage(): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(INTEGRATIONS_PERMISSION);
  const { data, error, refetch } = useQuery({ ...integrationQuery(person, id), enabled: allowed });
  if (!allowed) {
    return (
      <ConsolePage title={tc('console.menu.integrations')}>
        <NotAllowed />
      </ConsolePage>
    );
  }
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    return (
      <ConsolePage title={tc('console.menu.integrations')}>
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      </ConsolePage>
    );
  }
  const { integration } = data;
  return (
    <ConsolePage
      title={tc('console.integrations.rowLabel', {
        provider: integration.provider,
        environment: environmentName(integration.environment),
      })}
      actions={<Actions profile={data} />}
    >
      <p>
        <TextLink to={`${consoleBase}/integrations`}>{tc('console.integrations.back')}</TextLink>
      </p>
      <NothingConnectedYet />
      {data.requestId && (
        <InlineAlert tone="info" title={tc('console.integration.requestOpen')}>
          <TextLink to={`${consoleBase}/approvals/${data.requestId}`}>
            {tc('console.tenant.requestOpenLink')}
          </TextLink>
        </InlineAlert>
      )}
      <Tabs
        label={tc('console.integration.sections')}
        items={[
          {
            id: 'overview',
            label: tc('console.market.overview'),
            content: <Overview integration={integration} />,
          },
          {
            id: 'credentials',
            label: tc('console.integration.credentials'),
            content: <Credentials profile={data} />,
          },
          {
            id: 'activity',
            label: tc('console.market.activity'),
            content: (
              <RecordHistory
                query={integrationHistoryQuery(person, integration.id)}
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

type Change = 'details' | 'state' | 'credentials' | 'revoke';

function Actions({ profile }: { profile: IntegrationProfile }): ReactNode {
  const [open, setOpen] = useState<Change>();
  const { integration } = profile;
  const disabled = integration.status === 'disabled';
  const titles: Record<Change, string> = {
    details: tc('console.integration.changeDetails'),
    state: tc(disabled ? 'console.integration.enable' : 'console.integration.disable'),
    credentials: tc(
      profile.credential ? 'console.integration.replace' : 'console.integration.setCredentials',
    ),
    revoke: tc('console.integration.revoke'),
  };
  const shown: Change[] = ['details', 'state', 'credentials'];
  if (profile.credential) shown.push('revoke');
  return (
    <div className="cluster">
      {shown.map((change) => (
        <Button
          key={change}
          variant={change === 'revoke' ? 'danger' : 'secondary'}
          onClick={() => {
            setOpen(change);
          }}
        >
          {titles[change]}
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
          open === 'details' ? (
            <DetailsForm integration={integration} onDone={close} />
          ) : open === 'state' ? (
            <StateForm integration={integration} onDone={close} />
          ) : open === 'credentials' ? (
            <CredentialsForm profile={profile} onDone={close} />
          ) : (
            open === 'revoke' && <RevokeForm integration={integration} onDone={close} />
          )
        }
      </Dialog>
    </div>
  );
}

function listed(codes: readonly string[], name: (code: string) => string): string {
  return codes.length > 0 ? codes.map(name).join(', ') : tc('console.integration.noneListed');
}

function Overview({ integration }: { integration: IntegrationEntry }): ReactNode {
  const { settings } = integration;
  return (
    <DescriptionList
      items={[
        { label: tc('console.integrations.provider'), value: integration.provider },
        {
          label: tc('console.integrations.category'),
          value: categoryName(integration.category),
        },
        {
          label: tc('console.integrations.environment'),
          value: environmentName(integration.environment),
        },
        {
          label: tc('console.integration.configuration'),
          value: <IntegrationStatus status={integration.status} />,
        },
        {
          label: tc('console.integration.operational'),
          value: tc('console.integration.notChecked'),
        },
        {
          label: tc('console.integrations.markets'),
          value: listed(settings.markets, regionName),
        },
        {
          label: tc('console.integrations.currencies'),
          value: listed(settings.currencies, (code) =>
            tc('console.currencies.named', { code, name: currencyName(code) }),
          ),
        },
        { label: tc('console.market.note'), value: settings.note ?? tc('console.market.noNote') },
        { label: tc('console.integration.version'), value: integration.version },
        { label: tc('console.tenants.created'), value: <Moment at={integration.createdAt} /> },
        { label: tc('console.markets.updated'), value: <Moment at={integration.updatedAt} /> },
      ]}
    />
  );
}

function Credentials({ profile }: { profile: IntegrationProfile }): ReactNode {
  const { credential, waiting } = profile;
  return (
    <section className="stack measure" aria-labelledby="integration-credentials">
      <h2 id="integration-credentials">{tc('console.integration.credentials')}</h2>
      <p>{tc('console.integration.credentialsLead')}</p>
      {credential ? (
        <DescriptionList
          items={[
            {
              label: tc('console.integration.fields'),
              value: credential.fields.join(', '),
            },
            {
              label: tc('console.integration.values'),
              value: tc('console.integration.hidden'),
            },
            {
              label: tc('console.integration.setBy'),
              value: credential.setBy ?? tc('console.audit.someone'),
            },
            {
              label: tc('console.integration.inUseSince'),
              value: <Moment at={credential.activatedAt} />,
            },
          ]}
        />
      ) : (
        <p className="muted">{tc('console.integration.noCredentials')}</p>
      )}
      {waiting && (
        <InlineAlert tone="info" title={tc('console.integration.waiting')}>
          {tc('console.integration.waitingHint', {
            fields: waiting.fields.join(', '),
            name: waiting.requestedBy ?? tc('console.audit.someone'),
          })}
        </InlineAlert>
      )}
    </section>
  );
}

function problemText(code: string): string {
  return (
    knownText(`console.integrations.problems.${code}`) ??
    knownText(`console.registers.problems.${code}`) ??
    tc('console.change.problems.NOT_VALID')
  );
}

/** Field refusals in words, or false when the refusal is about more than fields. */
function fieldFault(refused: unknown, set: (fault: string) => void): boolean {
  if (!(refused instanceof ApiError) || refused.fields.length === 0) return false;
  const [first] = refused.fields;
  set(
    first?.field === 'markets' || first?.field === 'currencies'
      ? tc(`console.integrations.problems.${first.field}`)
      : problemText(first?.code ?? ''),
  );
  return true;
}

function DetailsForm({
  integration,
  onDone,
}: {
  integration: IntegrationEntry;
  onDone: () => void;
}): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const { settings } = integration;
  const [markets, setMarkets] = useState(settings.markets.join(', '));
  const [currencies, setCurrencies] = useState(settings.currencies.join(', '));
  const [note, setNote] = useState(settings.note ?? '');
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
              await apiSend('put', ['/api/v1/staff/integrations/{id}', integration.id], {
                settings: {
                  markets: codesIn(markets),
                  currencies: codesIn(currencies),
                  note: note.trim() || null,
                },
                version: integration.version,
                reason: reason.trim(),
              });
            } catch (refused) {
              if (fieldFault(refused, setFault)) return false;
              throw refused;
            }
            return true;
          },
          () => tc('console.integration.changed', { provider: integration.provider }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <SettingsFields
        markets={markets}
        currencies={currencies}
        note={note}
        onMarkets={setMarkets}
        onCurrencies={setCurrencies}
        onNote={setNote}
      />
      <ReasonInput id="integration-change-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.integration.save')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

function StateForm({
  integration,
  onDone,
}: {
  integration: IntegrationEntry;
  onDone: () => void;
}): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  const enabling = integration.status === 'disabled';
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
              await apiSend('post', ['/api/v1/staff/integrations/{id}/state', integration.id], {
                disabled: !enabling,
                version: integration.version,
                reason: reason.trim(),
              });
            } catch (refused) {
              if (fieldFault(refused, setFault)) return false;
              throw refused;
            }
            return true;
          },
          () =>
            tc(enabling ? 'console.registers.enabledDone' : 'console.registers.disabledDone', {
              name: integration.provider,
            }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      <p>{tc(enabling ? 'console.integration.enableLead' : 'console.integration.disableLead')}</p>
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <ReasonInput id="integration-state-reason" value={reason} onChange={setReason} />
      <div>
        <Button
          type="submit"
          variant={enabling ? 'primary' : 'danger'}
          isPending={isBusy}
          pendingLabel={tc('console.change.saving')}
        >
          {tc(enabling ? 'console.integration.enable' : 'console.integration.disable')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

interface Value {
  key: number;
  name: string;
  value: string;
}

/**
 * New credentials. Values are typed into password fields, sent once, sealed by the API and
 * never shown again: this form keeps nothing after it closes.
 */
function CredentialsForm({
  profile,
  onDone,
}: {
  profile: IntegrationProfile;
  onDone: () => void;
}): ReactNode {
  const navigate = useNavigate();
  const { run, isBusy, problem, identity } = useChange();
  const { integration } = profile;
  const first = profile.credential?.fields ?? [''];
  const [values, setValues] = useState<Value[]>(
    first.map((name, key) => ({ key, name, value: '' })),
  );
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  const change = (key: number, part: Partial<Value>) => {
    setValues((all) => all.map((one) => (one.key === key ? { ...one, ...part } : one)));
  };
  return (
    <form
      className="form"
      noValidate
      autoComplete="off"
      onSubmit={(event) => {
        event.preventDefault();
        const missing = values.some(({ name, value }) => !name.trim() || !value.trim())
          ? 'console.integrations.problems.values'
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
              const answer = await apiAsk(
                'post',
                ['/api/v1/staff/integrations/{id}/credentials', integration.id],
                (body) => typeof body.outcome === 'string',
                {
                  fields: values.map(({ name, value }) => ({ name: name.trim(), value })),
                  version: integration.version,
                  reason: reason.trim(),
                },
              );
              return answer.requestId ?? '';
            } catch (refused) {
              if (fieldFault(refused, setFault)) return false;
              throw refused;
            }
          },
          () => tc('console.integration.requested', { provider: integration.provider }),
        ).then((request) => {
          if (request === undefined || request === false) return;
          setValues([]);
          onDone();
          if (request) void navigate(`${consoleBase}/approvals/${request}`);
        });
      }}
    >
      <p>{tc('console.integration.credentialsFormLead')}</p>
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      {values.map(({ key, name, value }, index) => (
        <fieldset className="field fieldset" key={key}>
          <legend className="field-label">
            {tc('console.integration.valueNumber', { number: index + 1 })}
          </legend>
          <div className="field">
            <label className="field-label" htmlFor={`credential-${String(key)}-name`}>
              {tc('console.integration.fieldName')}
            </label>
            <p className="field-description" id={`credential-${String(key)}-hint`}>
              {tc('console.integration.fieldNameHint')}
            </p>
            <input
              id={`credential-${String(key)}-name`}
              className="input"
              autoComplete="off"
              spellCheck={false}
              maxLength={40}
              aria-describedby={`credential-${String(key)}-hint`}
              value={name}
              onChange={(event) => {
                change(key, { name: event.target.value });
              }}
            />
          </div>
          <div className="field">
            <label className="field-label" htmlFor={`credential-${String(key)}-value`}>
              {tc('console.integration.value')}
            </label>
            <input
              id={`credential-${String(key)}-value`}
              className="input"
              type="password"
              autoComplete="new-password"
              spellCheck={false}
              maxLength={4096}
              value={value}
              onChange={(event) => {
                change(key, { value: event.target.value });
              }}
            />
          </div>
          {values.length > 1 && (
            <div>
              <Button
                variant="secondary"
                aria-label={tc('console.integration.removeNamed', { number: index + 1 })}
                onClick={() => {
                  setValues((all) => all.filter((one) => one.key !== key));
                }}
              >
                {tc('console.marketForm.remove')}
              </Button>
            </div>
          )}
        </fieldset>
      ))}
      {values.length < 10 && (
        <div>
          <Button
            variant="secondary"
            onClick={() => {
              setValues((all) => [
                ...all,
                { key: Math.max(-1, ...all.map((one) => one.key)) + 1, name: '', value: '' },
              ]);
            }}
          >
            {tc('console.integration.addValue')}
          </Button>
        </div>
      )}
      <ReasonInput id="integration-credentials-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.integration.submitCredentials')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

function RevokeForm({
  integration,
  onDone,
}: {
  integration: IntegrationEntry;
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
                ['/api/v1/staff/integrations/{id}/credentials/revoke', integration.id],
                { version: integration.version, reason: reason.trim() },
              );
            } catch (refused) {
              if (fieldFault(refused, setFault)) return false;
              throw refused;
            }
            return true;
          },
          () => tc('console.integration.revoked', { provider: integration.provider }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      <p>{tc('console.integration.revokeLead')}</p>
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <ReasonInput id="integration-revoke-reason" value={reason} onChange={setReason} />
      <div>
        <Button
          type="submit"
          variant="danger"
          isPending={isBusy}
          pendingLabel={tc('console.change.saving')}
        >
          {tc('console.integration.revoke')}
        </Button>
      </div>
      {identity}
    </form>
  );
}
