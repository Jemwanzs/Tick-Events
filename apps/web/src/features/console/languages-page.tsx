import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';

import { ApiError, apiAsk, apiSend } from '../../shared/api/client';
import { LANGUAGES } from '../../shared/i18n';
import { tc } from '../../shared/i18n/console';
import { DataRegister, type Column } from '../../shared/register/data-register';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { Dialog } from '../../shared/ui/dialog';
import { Languages } from '../../shared/ui/icons';
import { EmptyState, InlineAlert } from '../../shared/ui/status';
import { ConsolePage, NotAllowed } from './console-page';
import { EnabledBadge } from './currencies-page';
import { MARKETS_PERMISSION } from './markets-page';
import { languageHistoryQuery, languagesQuery, type LanguageEntry } from './queries';
import { RecordHistory } from './record-history';
import { ConsoleUnread } from './refusal';
import { useChange } from './use-change';
import { useConsole } from './use-console';
import { ReasonInput, registerProblem } from './register-form';
import { languageName } from './words';

const DIRECTIONS = ['ltr', 'rtl'] as const;
const TRANSLATIONS = ['planned', 'translating', 'reviewed'] as const;

/** Whether the interface itself ships in this language. Only reviewed catalogues are shipped. */
function hasCatalogue(tag: string): boolean {
  return (LANGUAGES as readonly string[]).includes(tag);
}

/**
 * The languages markets may offer (D-294). Recording a translation's state here does
 * not translate anything; the interface offers only the catalogues it ships.
 */
export function LanguagesPage(): ReactNode {
  const { may } = useConsole();
  return (
    <ConsolePage title={tc('console.menu.languages')} lead={tc('console.languages.lead')}>
      {may(MARKETS_PERMISSION) ? <Register /> : <NotAllowed />}
    </ConsolePage>
  );
}

function Register(): ReactNode {
  const { person } = useConsole();
  const { data, error, refetch } = useQuery(languagesQuery(person));
  const [adding, setAdding] = useState(false);
  const [managing, setManaging] = useState<LanguageEntry>();
  const columns: readonly Column<LanguageEntry>[] = [
    {
      id: 'tag',
      header: tc('console.languages.language'),
      role: 'identifier',
      cell: ({ tag }) => tc('console.languages.named', { tag, name: languageName(tag) }),
    },
    {
      id: 'status',
      header: tc('console.registers.status'),
      role: 'status',
      cell: ({ status }) => <EnabledBadge status={status} />,
    },
    {
      id: 'translation',
      header: tc('console.languages.translation'),
      role: 'value',
      cell: ({ translation }) => tc(`console.languages.translation.${translationKey(translation)}`),
    },
    {
      id: 'catalogue',
      header: tc('console.languages.catalogue'),
      cell: ({ tag }) =>
        tc(hasCatalogue(tag) ? 'console.languages.shipped' : 'console.languages.notShipped'),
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
          aria-label={tc('console.registers.manageNamed', { name: entry.tag })}
          onClick={() => {
            setManaging(entry);
          }}
        >
          {tc('console.registers.manage')}
        </Button>
      ),
    },
  ];
  return (
    <>
      <InlineAlert tone="info" title={tc('console.languages.notTranslated')}>
        {tc('console.languages.notTranslatedHint')}
      </InlineAlert>
      <div>
        <Button
          onClick={() => {
            setAdding(true);
          }}
        >
          {tc('console.languages.add')}
        </Button>
      </div>
      <DataRegister
        label={tc('console.languages.register')}
        rows={data?.items ?? []}
        rowKey={({ id }) => id}
        rowLabel={({ tag }) => tag}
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
        empty={<EmptyState icon={Languages} title={tc('console.languages.none')} />}
      />
      <Dialog title={tc('console.languages.add')} isOpen={adding} onOpenChange={setAdding}>
        {(close) => <LanguageForm onDone={close} />}
      </Dialog>
      <Dialog
        title={
          managing
            ? tc('console.languages.named', { tag: managing.tag, name: languageName(managing.tag) })
            : ''
        }
        isOpen={managing !== undefined}
        onOpenChange={(open) => {
          if (!open) setManaging(undefined);
        }}
      >
        {(close) => managing && <LanguageForm entry={managing} onDone={close} />}
      </Dialog>
    </>
  );
}

function translationKey(translation: string): (typeof TRANSLATIONS)[number] | 'other' {
  return (TRANSLATIONS as readonly string[]).includes(translation)
    ? (translation as (typeof TRANSLATIONS)[number])
    : 'other';
}

/** Adds a language, or changes one when `entry` is given. */
function LanguageForm({ entry, onDone }: { entry?: LanguageEntry; onDone: () => void }): ReactNode {
  const { person } = useConsole();
  const { run, isBusy, problem, identity } = useChange();
  const [tag, setTag] = useState('');
  const [direction, setDirection] = useState(entry?.direction ?? 'ltr');
  const [translation, setTranslation] = useState(entry?.translation ?? 'planned');
  const [status, setStatus] = useState(entry?.status ?? 'enabled');
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  const prefix = entry ? `language-${entry.id}` : 'language-new';
  const unchanged =
    direction === entry?.direction && translation === entry.translation && status === entry.status;
  return (
    <div className="stack">
      {entry && (
        <DescriptionList
          items={[
            { label: tc('console.registers.markets'), value: entry.markets },
            {
              label: tc('console.languages.catalogue'),
              value: tc(
                hasCatalogue(entry.tag)
                  ? 'console.languages.shipped'
                  : 'console.languages.notShipped',
              ),
            },
          ]}
        />
      )}
      <form
        className="form"
        noValidate
        onSubmit={(event) => {
          event.preventDefault();
          if ((!entry && !tag.trim()) || !reason.trim()) {
            setFault(
              tc(
                !entry && !tag.trim()
                  ? 'console.languages.problems.tag'
                  : 'console.change.problems.reason',
              ),
            );
            return;
          }
          setFault(undefined);
          void run(
            async () => {
              try {
                if (entry) {
                  await apiSend('put', ['/api/v1/staff/languages/{id}', entry.id], {
                    direction,
                    translation,
                    status,
                    version: entry.version,
                    reason: reason.trim(),
                  });
                } else {
                  await apiAsk(
                    'post',
                    '/api/v1/staff/languages',
                    (body) => typeof body.id === 'string',
                    {
                      tag: tag.trim(),
                      direction,
                      translation,
                      reason: reason.trim(),
                    },
                  );
                }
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
              entry
                ? tc('console.languages.changed', { name: entry.tag })
                : tc('console.languages.added', { name: tag.trim() }),
          ).then((done) => {
            if (done) onDone();
          });
        }}
      >
        {problem}
        {fault && <InlineAlert tone="error" title={fault} announce />}
        {!entry && (
          <div className="field">
            <label className="field-label" htmlFor={`${prefix}-tag`}>
              {tc('console.languages.tag')}
            </label>
            <p className="field-description" id={`${prefix}-tag-hint`}>
              {tc('console.languages.tagHint')}
            </p>
            <input
              id={`${prefix}-tag`}
              className="input"
              autoComplete="off"
              maxLength={35}
              aria-describedby={`${prefix}-tag-hint`}
              value={tag}
              onChange={(event) => {
                setTag(event.target.value);
              }}
            />
          </div>
        )}
        <Choice
          id={`${prefix}-direction`}
          label={tc('console.languages.direction')}
          value={direction}
          onChange={setDirection}
          options={DIRECTIONS.map((one) => ({
            value: one,
            label: tc(`console.languages.direction.${one}`),
          }))}
        />
        <Choice
          id={`${prefix}-translation`}
          label={tc('console.languages.translation')}
          value={translation}
          onChange={setTranslation}
          options={TRANSLATIONS.map((one) => ({
            value: one,
            label: tc(`console.languages.translation.${one}`),
          }))}
        />
        {entry && (
          <Choice
            id={`${prefix}-status`}
            label={tc('console.registers.status')}
            value={status}
            onChange={setStatus}
            options={[
              { value: 'enabled', label: tc('console.registers.enabled') },
              { value: 'disabled', label: tc('console.registers.disabled') },
            ]}
          />
        )}
        <ReasonInput id={`${prefix}-reason`} value={reason} onChange={setReason} />
        <div>
          <Button
            type="submit"
            isDisabled={unchanged}
            isPending={isBusy}
            pendingLabel={tc('console.change.saving')}
          >
            {tc(entry ? 'console.languages.save' : 'console.languages.add')}
          </Button>
        </div>
        {identity}
      </form>
      {entry && (
        <RecordHistory
          query={languageHistoryQuery(person, entry.id)}
          title={tc('console.registers.history')}
          empty={tc('console.registers.historyNone')}
        />
      )}
    </div>
  );
}

function Choice({
  id,
  label,
  value,
  onChange,
  options,
}: {
  id: string;
  label: string;
  value: string;
  onChange: (value: string) => void;
  options: readonly { value: string; label: string }[];
}): ReactNode {
  return (
    <div className="field">
      <label className="field-label" htmlFor={id}>
        {label}
      </label>
      <select
        id={id}
        className="select"
        value={value}
        onChange={(event) => {
          onChange(event.target.value);
        }}
      >
        {options.map((option) => (
          <option key={option.value} value={option.value}>
            {option.label}
          </option>
        ))}
      </select>
    </div>
  );
}
