import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useNavigate } from 'react-router';

import { ApiError, apiAsk, apiSend } from '../../shared/api/client';
import { t } from '../../shared/i18n';
import { tc } from '../../shared/i18n/console';
import { Button } from '../../shared/ui/button';
import { TextLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { Choices } from './choice-fields';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import {
  acceptanceName,
  audienceName,
  kindName,
  LEGAL_MANAGE,
  legalProblem,
  legalVersionPath,
  ReviewedOnly,
} from './legal-page';
import { useLegalVersion } from './legal-version-page';
import {
  legalDocumentsQuery,
  type LegalCatalogue,
  type LegalVersion,
  type LegalWords,
} from './queries';
import { ConsoleUnread } from './refusal';
import { ReasonInput } from './register-form';
import { useChange } from './use-change';
import { useConsole } from './use-console';

/** The API's own limits. */
const LONGEST_TITLE = 120;
const LONGEST_BODY = 200_000;
const LONGEST_SUMMARY = 1000;

/** The problems with refused fields, each once. */
function problemsOf(refused: ApiError): string[] {
  return [...new Set(refused.fields.map(({ field, code }) => legalProblem(field, code)))];
}

function Faults({ faults }: { faults: readonly string[] }): ReactNode {
  if (faults.length === 0) return null;
  return (
    <InlineAlert tone="error" title={tc('console.plan.problems.title')} announce>
      <ul>
        {faults.map((fault) => (
          <li key={fault}>{fault}</li>
        ))}
      </ul>
    </InlineAlert>
  );
}

/** What is missing from the words, before asking the API. */
function missingWords(words: LegalWords): string[] {
  return [
    !words.title.trim() && tc('console.legal.problems.title.REQUIRED'),
    !words.body.trim() && tc('console.legal.problems.body.REQUIRED'),
    !words.changeSummary.trim() && tc('console.legal.problems.changeSummary.REQUIRED'),
  ].filter((fault): fault is string => typeof fault === 'string');
}

/** The fields every version has. */
function WordsFields({
  words,
  catalogue,
  onChange,
}: {
  words: LegalWords;
  catalogue: LegalCatalogue;
  onChange: (words: LegalWords) => void;
}): ReactNode {
  return (
    <>
      <div className="field">
        <label className="field-label" htmlFor="legal-title">
          {tc('console.legal.title')}
        </label>
        <input
          id="legal-title"
          className="input"
          autoComplete="off"
          maxLength={LONGEST_TITLE}
          value={words.title}
          onChange={(event) => {
            onChange({ ...words, title: event.target.value });
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="legal-body">
          {tc('console.legal.body')}
        </label>
        <p className="field-description" id="legal-body-hint">
          {tc('console.legal.bodyHint')}
        </p>
        <textarea
          id="legal-body"
          className="input"
          rows={16}
          maxLength={LONGEST_BODY}
          aria-describedby="legal-body-hint"
          value={words.body}
          onChange={(event) => {
            onChange({ ...words, body: event.target.value });
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="legal-summary">
          {tc('console.legal.changeSummary')}
        </label>
        <p className="field-description" id="legal-summary-hint">
          {tc('console.legal.changeSummaryHint')}
        </p>
        <textarea
          id="legal-summary"
          className="input"
          rows={2}
          maxLength={LONGEST_SUMMARY}
          aria-describedby="legal-summary-hint"
          value={words.changeSummary}
          onChange={(event) => {
            onChange({ ...words, changeSummary: event.target.value });
          }}
        />
      </div>
      <Choices
        name="legal-acceptance"
        label={tc('console.legal.acceptance')}
        options={catalogue.acceptance.map((one) => ({ value: one, label: acceptanceName(one) }))}
        value={words.acceptance}
        onChange={(acceptance) => {
          onChange({ ...words, acceptance });
        }}
      />
      <p className="field-description">{tc('console.legal.acceptanceHint')}</p>
    </>
  );
}

/** Adds a document with its first version, a draft that nobody reads. */
export function LegalNewPage(): ReactNode {
  const { may, person } = useConsole();
  const allowed = may(LEGAL_MANAGE);
  const { data, error, refetch } = useQuery({ ...legalDocumentsQuery(person), enabled: allowed });
  const title = tc('console.legal.add');
  const back = (
    <p>
      <TextLink to={`${consoleBase}/legal`}>{tc('console.legal.back')}</TextLink>
    </p>
  );
  if (!allowed || !data) {
    return (
      <ConsolePage title={title}>
        {back}
        {allowed ? (
          <ConsoleUnread
            error={error}
            onRetry={() => {
              void refetch();
            }}
          />
        ) : (
          <NotAllowed />
        )}
      </ConsolePage>
    );
  }
  return (
    <ConsolePage title={title} lead={tc('console.legal.addLead')}>
      {back}
      <ReviewedOnly />
      <NewForm catalogue={data.catalogue} />
    </ConsolePage>
  );
}

function NewForm({ catalogue }: { catalogue: LegalCatalogue }): ReactNode {
  const navigate = useNavigate();
  const { run, isBusy, problem, identity } = useChange();
  const [reference, setReference] = useState('');
  const [kind, setKind] = useState(catalogue.kinds[0] ?? '');
  const [audience, setAudience] = useState(catalogue.audiences[0] ?? '');
  const [country, setCountry] = useState('');
  const [words, setWords] = useState<LegalWords>({
    title: '',
    body: '',
    changeSummary: tc('console.legal.firstVersion'),
    acceptance: 'none',
  });
  const [reason, setReason] = useState('');
  const [faults, setFaults] = useState<string[]>([]);
  return (
    <form
      className="form measure"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const found = [
          !reference.trim() && tc('console.legal.problems.reference.REQUIRED'),
          kind === 'country_terms' &&
            !country.trim() &&
            tc('console.legal.problems.country.REQUIRED'),
          ...missingWords(words),
          !reason.trim() && tc('console.change.problems.reason'),
        ].filter((fault): fault is string => typeof fault === 'string');
        setFaults(found);
        if (found.length > 0) return;
        void run(
          async () => {
            try {
              return await apiAsk(
                'post',
                '/api/v1/staff/legal',
                (body) => typeof body.id === 'string' && typeof body.versionId === 'string',
                {
                  reference: reference.trim(),
                  kind,
                  audience,
                  country: country.trim() || null,
                  words,
                  reason: reason.trim(),
                },
              );
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                setFaults(problemsOf(refused));
                return false;
              }
              throw refused;
            }
          },
          () => tc('console.legal.added', { title: words.title.trim() }),
        ).then((made) => {
          if (made) void navigate(legalVersionPath(made.id, made.versionId));
        });
      }}
    >
      {problem}
      <Faults faults={faults} />
      <div className="field">
        <label className="field-label" htmlFor="legal-reference">
          {tc('console.legal.reference')}
        </label>
        <p className="field-description" id="legal-reference-hint">
          {tc('console.legal.referenceHint')}
        </p>
        <input
          id="legal-reference"
          className="input"
          autoComplete="off"
          spellCheck={false}
          maxLength={60}
          aria-describedby="legal-reference-hint"
          value={reference}
          onChange={(event) => {
            setReference(event.target.value.toLowerCase());
          }}
        />
      </div>
      <div className="field">
        <label className="field-label" htmlFor="legal-kind">
          {tc('console.legal.kind')}
        </label>
        <select
          id="legal-kind"
          className="select"
          value={kind}
          onChange={(event) => {
            setKind(event.target.value);
          }}
        >
          {catalogue.kinds.map((one) => (
            <option key={one} value={one}>
              {kindName(one)}
            </option>
          ))}
        </select>
      </div>
      <div className="field">
        <label className="field-label" htmlFor="legal-audience">
          {tc('console.legal.audience')}
        </label>
        <select
          id="legal-audience"
          className="select"
          value={audience}
          onChange={(event) => {
            setAudience(event.target.value);
          }}
        >
          {catalogue.audiences.map((one) => (
            <option key={one} value={one}>
              {audienceName(one)}
            </option>
          ))}
        </select>
      </div>
      <div className="field">
        <label className="field-label" htmlFor="legal-country">
          {tc('console.legal.country')}{' '}
          {kind !== 'country_terms' && (
            <span className="field-optional">{t('forms.optional')}</span>
          )}
        </label>
        <p className="field-description" id="legal-country-hint">
          {tc('console.legal.countryHint')}
        </p>
        <input
          id="legal-country"
          className="input"
          autoComplete="off"
          spellCheck={false}
          maxLength={2}
          aria-describedby="legal-country-hint"
          value={country}
          onChange={(event) => {
            setCountry(event.target.value.toUpperCase());
          }}
        />
      </div>
      <WordsFields words={words} catalogue={catalogue} onChange={setWords} />
      <ReasonInput id="legal-add-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.legal.add')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

/** Changes a draft's words, all at once. Only a draft changes, and nobody reads it. */
export function LegalDraftPage(): ReactNode {
  const { may } = useConsole();
  const title = tc('console.legal.editDraft');
  const { version, page } = useLegalVersion(title);
  if (!version) return page;
  const back = (
    <p>
      <TextLink to={legalVersionPath(version.documentId, version.id)}>
        {tc('console.plan.backToVersion', { number: version.number })}
      </TextLink>
    </p>
  );
  if (!may(LEGAL_MANAGE)) {
    return (
      <ConsolePage title={title}>
        {back}
        <NotAllowed />
      </ConsolePage>
    );
  }
  return (
    <ConsolePage
      title={title}
      lead={tc('console.legal.editLead', { title: version.words.title, number: version.number })}
    >
      {back}
      {version.state !== 'draft' ? (
        <InlineAlert tone="info" title={tc('console.legal.problems.state.NOT_DRAFT')} />
      ) : version.requestId ? (
        <InlineAlert tone="info" title={tc('console.legal.requestOpen')}>
          {tc('console.legal.requestOpenHint')}
        </InlineAlert>
      ) : (
        <DraftForm key={version.revision} version={version} />
      )}
    </ConsolePage>
  );
}

function DraftForm({ version }: { version: LegalVersion }): ReactNode {
  const navigate = useNavigate();
  const { run, isBusy, problem, identity } = useChange();
  const [words, setWords] = useState<LegalWords>(version.words);
  const [reason, setReason] = useState('');
  const [faults, setFaults] = useState<string[]>([]);
  const reviewed = version.reviewedRevision === version.revision;
  return (
    <form
      className="form measure"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const found = missingWords(words);
        setFaults(found);
        if (found.length > 0) return;
        void run(
          async () => {
            try {
              await apiSend(
                'put',
                ['/api/v1/staff/legal/{id}/versions/{version}', version.documentId, version.id],
                { revision: version.revision, words, reason: reason.trim() || null },
              );
              return true;
            } catch (refused) {
              if (refused instanceof ApiError && refused.fields.length > 0) {
                setFaults(problemsOf(refused));
                return false;
              }
              throw refused;
            }
          },
          () => tc('console.plan.draftSaved', { number: version.number }),
        ).then((saved) => {
          if (saved) void navigate(legalVersionPath(version.documentId, version.id));
        });
      }}
    >
      {reviewed && <InlineAlert tone="warning" title={tc('console.legal.changeClearsReview')} />}
      {problem}
      <Faults faults={faults} />
      <WordsFields words={words} catalogue={version.catalogue} onChange={setWords} />
      <div className="field">
        <label className="field-label" htmlFor="legal-draft-reason">
          {tc('console.change.reason')}
          <span className="field-optional"> {t('forms.optional')}</span>
        </label>
        <input
          id="legal-draft-reason"
          className="input"
          autoComplete="off"
          maxLength={1000}
          value={reason}
          onChange={(event) => {
            setReason(event.target.value);
          }}
        />
      </div>
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.legal.saveDraft')}
        </Button>
      </div>
      {identity}
    </form>
  );
}
