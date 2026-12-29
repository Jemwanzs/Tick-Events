import { useQuery } from '@tanstack/react-query';
import { useId, useState, type ReactNode } from 'react';
import { useParams } from 'react-router';

import { ApiError, apiAsk } from '../../shared/api/client';
import { knownText, tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { ConfirmDialog } from '../../shared/ui/dialog';
import { TextLink } from '../../shared/ui/link';
import { StatusBadge } from '../../shared/ui/status-badge';
import { InlineAlert } from '../../shared/ui/status';
import { Moment, useMoments } from '../account/security/moment';
import { consoleBase } from './console-area';
import { ConsolePage } from './console-page';
import { approvalQuery, type ApprovalRequest } from './queries';
import { ConsoleUnread } from './refusal';
import { useChange } from './use-change';
import { useConsole } from './use-console';
import { requestText, settingUnit, statusName, statusTone, unitName } from './words';

/** The API's own limit. */
const LONGEST_NOTE = 1000;

/** One request: what it would change, why, where it stands, and what the reader may do. */
export function ApprovalPage(): ReactNode {
  const { person } = useConsole();
  const { id = '' } = useParams();
  const { data, error, refetch } = useQuery(approvalQuery(person, id));
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    return (
      <ConsolePage title={tc('console.menu.approvals')}>
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      </ConsolePage>
    );
  }
  return <Request request={data} />;
}

/** The version a request to publish a legal document is about, so the approver reads it. */
function legalVersion(request: ApprovalRequest): string | undefined {
  const { versionId } = request.change as Record<string, unknown>;
  return typeof versionId === 'string' ? versionId : undefined;
}

function isRequest(body: Partial<ApprovalRequest>): boolean {
  return typeof body.id === 'string' && typeof body.status === 'string';
}

type Step = 'approve' | 'reject' | 'return' | 'cancel' | 'carry-out';

/** One step on a request. The API answers with the request as it is afterwards. */
function sendStep(id: string, step: Step, note: string | null): Promise<ApprovalRequest> {
  switch (step) {
    case 'approve':
      return apiAsk('post', ['/api/v1/staff/approvals/{id}/approve', id], isRequest, { note });
    case 'reject':
      return apiAsk('post', ['/api/v1/staff/approvals/{id}/reject', id], isRequest, { note });
    case 'return':
      return apiAsk('post', ['/api/v1/staff/approvals/{id}/return', id], isRequest, { note });
    case 'cancel':
      return apiAsk('post', ['/api/v1/staff/approvals/{id}/cancel', id], isRequest);
    case 'carry-out':
      return apiAsk('post', ['/api/v1/staff/approvals/{id}/carry-out', id], isRequest);
  }
}

function Request({ request }: { request: ApprovalRequest }): ReactNode {
  const moments = useMoments();
  const { run, isBusy, problem, identity } = useChange();
  const take = (step: Step, note: string | null, done: string) =>
    run(
      () => sendStep(request.id, step, note),
      () => done,
    );
  const allowed = new Set(request.allowed);
  const waiting = request.status === 'pending' && request.singleApprover;
  const legal = request.targetKind === 'legal' ? legalVersion(request) : undefined;
  return (
    <ConsolePage title={requestText(request)}>
      <p>
        <TextLink to={`${consoleBase}/approvals`}>{tc('console.approvals.back')}</TextLink>
      </p>
      {request.targetKind === 'discount' && (
        <p>
          <TextLink to={`${consoleBase}/discounts/${request.targetId}`}>
            {tc('console.approval.openDiscount')}
          </TextLink>
        </p>
      )}
      {legal !== undefined && (
        <p>
          <TextLink to={`${consoleBase}/legal/${request.targetId}/versions/${legal}`}>
            {tc('console.approval.readLegal')}
          </TextLink>
        </p>
      )}
      {request.targetKind === 'tenant' && (
        <p>
          <TextLink to={`${consoleBase}/tenants/${request.targetId}`}>
            {tc('console.approval.openTenant')}
          </TextLink>
        </p>
      )}
      <div>
        <StatusBadge tone={statusTone(request.status)}>{statusName(request.status)}</StatusBadge>
      </div>
      <DescriptionList
        items={[
          { label: tc('console.approval.reason'), value: request.reason },
          {
            label: tc('console.approval.by'),
            value: request.requestedBy && (
              <>
                {request.requestedBy} · <Moment at={request.createdAt} />
              </>
            ),
          },
          ...(request.decidedBy && request.decidedAt
            ? [
                {
                  label: tc('console.approval.decidedBy'),
                  value: (
                    <>
                      {request.decidedBy} · <Moment at={request.decidedAt} />
                    </>
                  ),
                },
              ]
            : []),
          ...(['pending', 'returned', 'approved'].includes(request.status)
            ? [{ label: tc('console.approval.expires'), value: <Moment at={request.expiresAt} /> }]
            : []),
        ]}
      />
      {waiting && (
        <InlineAlert tone="info" title={tc('console.approval.status.pending')}>
          {tc(request.mine ? 'console.approval.aloneMine' : 'console.approval.alone', {
            when: moments(request.waitUntil),
          })}
        </InlineAlert>
      )}
      {request.noSecondPerson && (
        <InlineAlert tone="warning" title={tc('console.approval.status.approved')}>
          {tc('console.approval.noSecondPerson')}
        </InlineAlert>
      )}
      {problem}
      {(allowed.has('approve') || allowed.has('reject') || allowed.has('return')) && (
        <Decision allowed={allowed} isBusy={isBusy} take={take} />
      )}
      {allowed.has('carry_out') && (
        <section className="stack measure" aria-labelledby="approval-carry-out">
          <h2 id="approval-carry-out">{tc('console.approval.carryOut')}</h2>
          <p>{tc('console.approval.toCarryOut')}</p>
          <div>
            <Button
              isPending={isBusy}
              onClick={() => {
                void take('carry-out', null, tc('console.approval.carriedOut'));
              }}
            >
              {tc('console.approval.carryOut')}
            </Button>
          </div>
        </section>
      )}
      {allowed.has('resubmit') && <Resubmit request={request} />}
      {allowed.has('cancel') && (
        <CancelButton
          isBusy={isBusy}
          onConfirm={() => {
            void take('cancel', null, tc('console.approval.cancelled'));
          }}
        />
      )}
      <Steps request={request} />
      {identity}
    </ConsolePage>
  );
}

function Decision({
  allowed,
  isBusy,
  take,
}: {
  allowed: ReadonlySet<string>;
  isBusy: boolean;
  take: (step: Step, note: string | null, done: string) => Promise<unknown>;
}): ReactNode {
  const noteId = useId();
  const [note, setNote] = useState('');
  const [missing, setMissing] = useState(false);
  const written = note.trim();
  const needsNote = (step: Step, done: string) => {
    if (written === '') {
      setMissing(true);
      document.getElementById(noteId)?.focus();
      return;
    }
    setMissing(false);
    void take(step, written, done);
  };
  return (
    <section className="stack measure" aria-labelledby={`${noteId}-title`}>
      <h2 id={`${noteId}-title`}>{tc('console.approval.decide')}</h2>
      <div className="field">
        <label className="field-label" htmlFor={noteId}>
          {tc('console.approval.note')}
        </label>
        <p className="field-description" id={`${noteId}-description`}>
          {tc('console.approval.noteHint')}
        </p>
        {missing && (
          <p className="field-error" id={`${noteId}-error`}>
            {tc('console.approval.noteNeeded')}
          </p>
        )}
        <textarea
          id={noteId}
          className="input"
          rows={3}
          maxLength={LONGEST_NOTE}
          aria-invalid={missing || undefined}
          aria-describedby={`${noteId}-description${missing ? ` ${noteId}-error` : ''}`}
          value={note}
          onChange={(event) => {
            setNote(event.target.value);
          }}
        />
      </div>
      <div className="cluster">
        {allowed.has('approve') && (
          <Button
            isPending={isBusy}
            onClick={() => {
              void take('approve', written || null, tc('console.approval.approved'));
            }}
          >
            {tc('console.approval.approve')}
          </Button>
        )}
        {allowed.has('return') && (
          <Button
            variant="secondary"
            isPending={isBusy}
            onClick={() => {
              needsNote('return', tc('console.approval.returned'));
            }}
          >
            {tc('console.approval.return')}
          </Button>
        )}
        {allowed.has('reject') && (
          <Button
            variant="danger"
            isPending={isBusy}
            onClick={() => {
              needsNote('reject', tc('console.approval.rejected'));
            }}
          >
            {tc('console.approval.reject')}
          </Button>
        )}
      </div>
    </section>
  );
}

function CancelButton({
  isBusy,
  onConfirm,
}: {
  isBusy: boolean;
  onConfirm: () => void;
}): ReactNode {
  const [isOpen, setOpen] = useState(false);
  return (
    <div>
      <Button
        variant="secondary"
        isPending={isBusy}
        onClick={() => {
          setOpen(true);
        }}
      >
        {tc('console.approval.cancel')}
      </Button>
      <ConfirmDialog
        title={tc('console.approval.cancelTitle')}
        confirmLabel={tc('console.approval.cancel')}
        isOpen={isOpen}
        onOpenChange={setOpen}
        onConfirm={onConfirm}
      >
        <p>{tc('console.approval.cancelLead')}</p>
      </ConfirmDialog>
    </div>
  );
}

/** The person who asked changes a request that was sent back, and sends it again. */
function Resubmit({ request }: { request: ApprovalRequest }): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const valueId = useId();
  const change = request.change as { key?: string; to?: number };
  const [value, setValue] = useState(String(change.to ?? ''));
  const [reason, setReason] = useState(request.reason);
  const unit = change.key ? settingUnit(change.key) : undefined;
  return (
    <section className="stack measure" aria-labelledby={`${valueId}-title`}>
      <h2 id={`${valueId}-title`}>{tc('console.approval.resubmit')}</h2>
      <p>{tc('console.approval.resubmitLead')}</p>
      {problem}
      <form
        className="form"
        onSubmit={(event) => {
          event.preventDefault();
          void run(
            () =>
              apiAsk('post', ['/api/v1/staff/approvals/{id}/resubmit', request.id], isRequest, {
                value: Number(value),
                reason,
              }),
            () => tc('console.approval.resubmitted'),
          );
        }}
      >
        <div className="field">
          <label className="field-label" htmlFor={valueId}>
            {tc('console.settings.newValue', { unit: unit ? unitName(unit) : '' })}
          </label>
          <input
            id={valueId}
            className="input"
            inputMode="numeric"
            autoComplete="off"
            value={value}
            onChange={(event) => {
              setValue(event.target.value);
            }}
          />
        </div>
        <div className="field">
          <label className="field-label" htmlFor={`${valueId}-reason`}>
            {tc('console.settings.reason')}
          </label>
          <input
            id={`${valueId}-reason`}
            className="input"
            maxLength={LONGEST_NOTE}
            autoComplete="off"
            value={reason}
            onChange={(event) => {
              setReason(event.target.value);
            }}
          />
        </div>
        <div>
          <Button type="submit" isPending={isBusy}>
            {tc('console.approval.resubmit')}
          </Button>
        </div>
      </form>
      {identity}
    </section>
  );
}

function Steps({ request }: { request: ApprovalRequest }): ReactNode {
  return (
    <section className="stack measure" aria-labelledby="approval-history">
      <h2 id="approval-history">{tc('console.approval.history')}</h2>
      <ol className="activity">
        {request.steps.map((step, index) => (
          <li key={`${step.action}-${String(index)}`}>
            <span className="activity-what">
              {knownText(`console.approval.step.${step.action}`, {
                by: step.by ?? tc('console.audit.someone'),
              }) ?? tc('console.approval.step.other')}
            </span>
            {step.note && (
              <span>
                {knownText(`console.approval.noteCode.${step.note}`) ??
                  tc('console.approval.stepNote', { note: step.note })}
              </span>
            )}
            <span className="muted">
              <Moment at={step.occurredAt} />
            </span>
          </li>
        ))}
      </ol>
    </section>
  );
}
