import { today } from '@internationalized/date';
import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useNavigate, useParams } from 'react-router';

import { ApiError, apiAsk, apiSend } from '../../shared/api/client';
import { tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { Dialog } from '../../shared/ui/dialog';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { Moment, useOwnTimeZone } from '../account/security/moment';
import { Choices, dayStart } from './choice-fields';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import {
  acceptanceName,
  LEGAL_MANAGE,
  LegalState,
  legalPath,
  legalProblem,
  legalVersionPath,
  ReviewedOnly,
} from './legal-page';
import { legalVersionQuery, type LegalVersion } from './queries';
import { ConsoleUnread } from './refusal';
import { ReasonInput } from './register-form';
import { useChange } from './use-change';
import { useConsole } from './use-console';

/** Reads the version a page is about, or the page to show instead of it. */
export function useLegalVersion(
  title: string,
): { version: LegalVersion; page?: undefined } | { version?: undefined; page: ReactNode } {
  const { may, person } = useConsole();
  const { id = '', version: versionId = '' } = useParams();
  const allowed = may(LEGAL_MANAGE);
  const { data, error, refetch } = useQuery({
    ...legalVersionQuery(person, id, versionId),
    enabled: allowed,
  });
  if (data && allowed) return { version: data };
  if (allowed && error instanceof ApiError && error.status === 404) {
    return { page: <NotFoundPage /> };
  }
  return {
    page: (
      <ConsolePage title={title}>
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
    ),
  };
}

/** The words as typed: a blank line starts a paragraph, and a line end is kept. */
export function LegalText({ body }: { body: string }): ReactNode {
  const paragraphs = body.split(/\n\s*\n/).filter((one) => one.trim() !== '');
  return (
    <div className="stack measure">
      {/* Paragraphs have no identity beyond their place, and the text never reorders. */}
      {paragraphs.map((paragraph, index) => (
        <p key={index}>
          {paragraph.split('\n').map((line, at) => (
            <span key={at}>
              {at > 0 && <br />}
              {line}
            </span>
          ))}
        </p>
      ))}
    </div>
  );
}

/** One version of a legal document: its words, its review and what may be done with it. */
export function LegalVersionPage(): ReactNode {
  const { version, page } = useLegalVersion(tc('console.menu.legal'));
  if (!version) return page;
  const reviewed = version.reviewedRevision === version.revision;
  return (
    <ConsolePage
      title={tc('console.legal.versionTitle', {
        title: version.words.title,
        number: version.number,
      })}
      actions={<Actions version={version} />}
    >
      <p>
        <TextLink to={legalPath(version.documentId)}>
          {tc('console.legal.backToDocument', { reference: version.reference })}
        </TextLink>
      </p>
      {version.state === 'draft' && <ReviewedOnly />}
      {version.requestId && (
        <InlineAlert tone="info" title={tc('console.legal.requestOpen')}>
          <TextLink to={`${consoleBase}/approvals/${version.requestId}`}>
            {tc('console.tenant.requestOpenLink')}
          </TextLink>
        </InlineAlert>
      )}
      {version.state === 'draft' && !reviewed && (
        <InlineAlert
          tone="warning"
          title={tc(
            version.reviewStatement
              ? 'console.legal.changedSinceReview'
              : 'console.legal.unreviewed',
          )}
        >
          {tc('console.legal.unreviewedHint')}
        </InlineAlert>
      )}
      <section className="stack" aria-labelledby="legal-facts">
        <h2 id="legal-facts">{tc('console.legal.facts')}</h2>
        <DescriptionList
          items={[
            { label: tc('console.registers.status'), value: <LegalState state={version.state} /> },
            { label: tc('console.legal.reference'), value: <code>{version.reference}</code> },
            { label: tc('console.legal.changeSummary'), value: version.words.changeSummary },
            {
              label: tc('console.legal.acceptance'),
              value: acceptanceName(version.words.acceptance),
            },
            {
              label: tc('console.legal.effectiveFrom'),
              value: version.effectiveFrom ? <Moment at={version.effectiveFrom} /> : undefined,
            },
            { label: tc('console.legal.publishedBy'), value: version.publishedBy },
            {
              label: tc('console.markets.updated'),
              value: <Moment at={version.updatedAt} />,
            },
          ]}
        />
      </section>
      <section className="stack" aria-labelledby="legal-review">
        <h2 id="legal-review">{tc('console.legal.review')}</h2>
        {version.reviewStatement ? (
          <DescriptionList
            items={[
              { label: tc('console.legal.reviewStatement'), value: version.reviewStatement },
              { label: tc('console.legal.reviewedBy'), value: version.reviewedBy },
              {
                label: tc('console.legal.reviewedAt'),
                value: version.reviewedAt ? <Moment at={version.reviewedAt} /> : undefined,
              },
              {
                label: tc('console.legal.reviewCovers'),
                value: reviewed
                  ? tc('console.legal.reviewCoversThese')
                  : tc('console.legal.reviewCoversEarlier'),
              },
            ]}
          />
        ) : (
          <p>{tc('console.legal.noReview')}</p>
        )}
      </section>
      <section className="stack" aria-labelledby="legal-words">
        <h2 id="legal-words">{tc('console.legal.body')}</h2>
        <LegalText body={version.words.body} />
      </section>
    </ConsolePage>
  );
}

type Move = 'review' | 'publish';

function Actions({ version }: { version: LegalVersion }): ReactNode {
  const { may } = useConsole();
  const [open, setOpen] = useState<Move>();
  if (!may(LEGAL_MANAGE) || version.state !== 'draft' || version.requestId) return null;
  const reviewed = version.reviewedRevision === version.revision;
  const titles: Record<Move, string> = {
    review: tc('console.legal.recordReview'),
    publish: tc('console.plan.askToPublish'),
  };
  const moves: Move[] = reviewed ? ['publish'] : ['review'];
  return (
    <div className="cluster">
      <ButtonLink
        to={`${legalVersionPath(version.documentId, version.id)}/edit`}
        variant="secondary"
      >
        {tc('console.legal.editDraft')}
      </ButtonLink>
      {moves.map((move) => (
        <Button
          key={move}
          onClick={() => {
            setOpen(move);
          }}
        >
          {titles[move]}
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
          open === 'review' ? (
            <ReviewForm version={version} onDone={close} />
          ) : (
            open === 'publish' && <PublishForm version={version} onDone={close} />
          )
        }
      </Dialog>
    </div>
  );
}

function faultOf(refused: unknown, setFault: (fault: string) => void): false {
  if (refused instanceof ApiError && refused.fields.length > 0) {
    setFault(
      [...new Set(refused.fields.map(({ field, code }) => legalProblem(field, code)))].join(' '),
    );
    return false;
  }
  throw refused;
}

function ReviewForm({ version, onDone }: { version: LegalVersion; onDone: () => void }): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const [statement, setStatement] = useState('');
  const [fault, setFault] = useState<string>();
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        if (!statement.trim()) {
          setFault(tc('console.legal.problems.statement.REQUIRED'));
          return;
        }
        setFault(undefined);
        void run(
          async () => {
            try {
              await apiSend(
                'post',
                [
                  '/api/v1/staff/legal/{id}/versions/{version}/review',
                  version.documentId,
                  version.id,
                ],
                { revision: version.revision, statement: statement.trim() },
              );
              return true;
            } catch (refused) {
              return faultOf(refused, setFault);
            }
          },
          () => tc('console.legal.reviewRecorded', { number: version.number }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      <p>{tc('console.legal.recordReviewLead')}</p>
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <div className="field">
        <label className="field-label" htmlFor="legal-statement">
          {tc('console.legal.reviewStatement')}
        </label>
        <p className="field-description" id="legal-statement-hint">
          {tc('console.legal.reviewStatementHint')}
        </p>
        <textarea
          id="legal-statement"
          className="input"
          rows={3}
          maxLength={1000}
          aria-describedby="legal-statement-hint"
          value={statement}
          onChange={(event) => {
            setStatement(event.target.value);
          }}
        />
      </div>
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.legal.recordReview')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

function PublishForm({
  version,
  onDone,
}: {
  version: LegalVersion;
  onDone: () => void;
}): ReactNode {
  const navigate = useNavigate();
  const timeZone = useOwnTimeZone();
  const { run, isBusy, problem, identity } = useChange();
  const [later, setLater] = useState(false);
  const [day, setDay] = useState('');
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  const tomorrow = today(timeZone).add({ days: 1 }).toString();
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const effectiveFrom = later ? dayStart(day, timeZone) : undefined;
        const missing =
          later && !effectiveFrom
            ? 'console.discounts.missing.day'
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
                [
                  '/api/v1/staff/legal/{id}/versions/{version}/publish',
                  version.documentId,
                  version.id,
                ],
                (body) => typeof body.outcome === 'string',
                {
                  revision: version.revision,
                  effectiveFrom: effectiveFrom ?? null,
                  reason: reason.trim(),
                },
              );
              return answer.requestId ?? '';
            } catch (refused) {
              return faultOf(refused, setFault);
            }
          },
          () => tc('console.legal.publishAsked', { number: version.number }),
        ).then((request) => {
          if (request === undefined || request === false) return;
          onDone();
          if (request) void navigate(`${consoleBase}/approvals/${request}`);
        });
      }}
    >
      <p>{tc('console.legal.publishLead', { number: version.number })}</p>
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <Choices
        name="legal-when"
        label={tc('console.legal.effectiveFrom')}
        options={[false, true].map((one) => ({
          value: String(one),
          label: tc(one ? 'console.feature.fromDay' : 'console.discounts.onApproval'),
        }))}
        value={String(later)}
        onChange={(chosen) => {
          setLater(chosen === 'true');
        }}
      />
      {later && (
        <div className="field">
          <label className="field-label" htmlFor="legal-day">
            {tc('console.feature.day')}
          </label>
          <input
            id="legal-day"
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
      <ReasonInput id="legal-publish-reason" value={reason} onChange={setReason} />
      <div>
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.plan.publishSubmit')}
        </Button>
      </div>
      {identity}
    </form>
  );
}
