import { useInfiniteQuery, useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useParams } from 'react-router';
import * as v from 'valibot';

import { ApiError, apiAsk } from '../../shared/api/client';
import { TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { Button } from '../../shared/ui/button';
import { TextLink } from '../../shared/ui/link';
import { Cancelled, Problem } from '../account/problem';
import { Waiting } from '../account/security/waiting';
import { Entry } from './audit-page';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import { settingHistoryQuery, settingsQuery, type PlatformSetting } from './queries';
import { ConsoleUnread } from './refusal';
import { PERMISSION, SettingFacts } from './settings-page';
import { useChange } from './use-change';
import { useConsole } from './use-console';
import { settingHint, settingName, unitName } from './words';

/** The API's own limit. */
const LONGEST_REASON = 1000;

/** One setting: what it is, a change to it, and every change so far. */
export function SettingPage(): ReactNode {
  const { may, person } = useConsole();
  const { key = '' } = useParams();
  const { data, error, refetch } = useQuery({ ...settingsQuery(person), enabled: may(PERMISSION) });
  if (!may(PERMISSION)) {
    return (
      <ConsolePage title={tc('console.menu.settings')}>
        <NotAllowed />
      </ConsolePage>
    );
  }
  if (!data) {
    return (
      <ConsolePage title={tc('console.menu.settings')}>
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      </ConsolePage>
    );
  }
  const setting = data.items.find((item) => item.key === key);
  if (!setting) return <NotFoundPage />;
  return (
    <ConsolePage title={settingName(setting.key)} lead={settingHint(setting.key)}>
      <p>
        <TextLink to={`${consoleBase}/settings`}>{tc('console.settings.back')}</TextLink>
      </p>
      <SettingFacts setting={setting} />
      <p className="measure">{looserText(setting)}</p>
      <ChangeForm key={setting.version} setting={setting} />
      <History settingKey={setting.key} />
    </ConsolePage>
  );
}

function looserText({ loosensWhen }: PlatformSetting): string {
  if (loosensWhen === 'higher') return tc('console.settings.looserHigher');
  if (loosensWhen === 'lower') return tc('console.settings.looserLower');
  return tc('console.settings.looserNever');
}

function isOutcome(body: { outcome?: string }): boolean {
  return body.outcome === 'changed' || body.outcome === 'requested';
}

function ChangeForm({ setting }: { setting: PlatformSetting }): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const range = { min: setting.min, max: setting.max };
  const form = useSchemaForm(
    v.object({
      value: v.pipe(
        v.string(),
        v.trim(),
        v.regex(/^\d+$/, tc('console.settings.problems.value', range)),
        v.transform(Number),
        v.minValue(setting.min, tc('console.settings.problems.value', range)),
        v.maxValue(setting.max, tc('console.settings.problems.value', range)),
        v.notValue(setting.value, tc('console.settings.problems.unchanged')),
      ),
      reason: v.pipe(
        v.string(),
        v.trim(),
        v.nonEmpty(tc('console.settings.problems.reason')),
        v.maxLength(LONGEST_REASON, tc('console.settings.problems.reason')),
      ),
    }),
    { value: '', reason: '' },
  );
  return (
    <section className="stack measure" aria-labelledby="setting-change">
      <h2 id="setting-change">{tc('console.settings.change')}</h2>
      {problem}
      <Form
        form={form}
        onValid={async ({ value, reason }) => {
          await run(
            async () => {
              try {
                return await apiAsk(
                  'put',
                  ['/api/v1/staff/settings/{key}', setting.key],
                  isOutcome,
                  { version: setting.version, value, reason },
                );
              } catch (refused) {
                if (!(refused instanceof ApiError) || refused.fields.length === 0) throw refused;
                for (const { field } of refused.fields) {
                  const message =
                    field === 'reason'
                      ? tc('console.settings.problems.reason')
                      : tc('console.settings.problems.value', range);
                  form.setError(field === 'reason' ? 'reason' : 'value', {
                    type: 'server',
                    message,
                  });
                }
                // Shown beside the fields, not again above them.
                throw new Cancelled();
              }
            },
            ({ outcome }) =>
              outcome === 'changed'
                ? tc('console.settings.done')
                : tc('console.settings.requested'),
          );
        }}
      >
        <TextField
          name="value"
          label={tc('console.settings.newValue', { unit: unitName(setting.unit) })}
          description={tc('console.settings.newValueHint', range)}
          inputMode="numeric"
          autoComplete="off"
        />
        <TextField
          name="reason"
          label={tc('console.settings.reason')}
          description={tc('console.settings.reasonHint')}
          autoComplete="off"
        />
        <div>
          <Button type="submit" isPending={isBusy} pendingLabel={tc('console.settings.saving')}>
            {tc('console.settings.save')}
          </Button>
        </div>
      </Form>
      {identity}
    </section>
  );
}

function History({ settingKey }: { settingKey: string }): ReactNode {
  const { person } = useConsole();
  const { data, error, refetch, hasNextPage, fetchNextPage, isFetchingNextPage } = useInfiniteQuery(
    settingHistoryQuery(person, settingKey),
  );
  const records = data?.pages.flatMap(({ items }) => items) ?? [];
  return (
    <section className="stack measure" aria-labelledby="setting-history">
      <h2 id="setting-history">{tc('console.settings.history')}</h2>
      {!data ? (
        <Waiting
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      ) : records.length === 0 ? (
        <p>{tc('console.settings.historyNone')}</p>
      ) : (
        <ol className="activity">
          {records.map((record) => (
            <Entry key={record.id} record={record} />
          ))}
        </ol>
      )}
      {data && error !== null && <Problem error={error} />}
      {hasNextPage && (
        <div>
          <Button
            variant="secondary"
            isPending={isFetchingNextPage}
            onClick={() => {
              void fetchNextPage();
            }}
          >
            {tc('console.audit.older')}
          </Button>
        </div>
      )}
    </section>
  );
}
