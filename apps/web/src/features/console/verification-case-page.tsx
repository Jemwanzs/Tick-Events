import { today } from '@internationalized/date';
import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useParams } from 'react-router';

import { ApiError, apiSend } from '../../shared/api/client';
import { t } from '../../shared/i18n';
import { knownText, tc } from '../../shared/i18n/console';
import { NotFoundPage } from '../../shared/not-found-page';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { Dialog } from '../../shared/ui/dialog';
import { TextLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import { Moment, useOwnTimeZone } from '../account/security/moment';
import { Waiting } from '../account/security/waiting';
import { dayStart } from './choice-fields';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import {
  verificationCaseQuery,
  verificationReviewersQuery,
  type CaseEntry,
  type CaseProfile,
  type CaseStepEntry,
} from './queries';
import { ConsoleUnread } from './refusal';
import { ReasonInput } from './register-form';
import { useChange } from './use-change';
import { useConsole } from './use-console';
import { CaseStatus, caseName, orFault, VERIFICATION_REVIEW, askedOf } from './verification-page';

/** The steps a reviewer can take, in the order a review usually goes (D-328). */
const STEPS = [
  'received',
  'assigned',
  'review_started',
  'information_requested',
  'verified',
  'rejected',
] as const;
type Step = (typeof STEPS)[number];

/** Steps that need a reason, and steps that need what was received or checked. */
const NEEDS_REASON: readonly Step[] = ['information_requested', 'verified', 'rejected'];
const NEEDS_EVIDENCE: readonly Step[] = ['received', 'verified'];

/** One verification case: what it asks for, the steps a reviewer may take, and every step taken. */
export function VerificationCasePage(): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(VERIFICATION_REVIEW);
  const { data, error, refetch } = useQuery({
    ...verificationCaseQuery(person, id),
    enabled: allowed,
  });
  if (!allowed) {
    return (
      <ConsolePage title={tc('console.menu.verification')}>
        <NotAllowed />
      </ConsolePage>
    );
  }
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    return (
      <ConsolePage title={tc('console.menu.verification')}>
        <ConsoleUnread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      </ConsolePage>
    );
  }
  return <Case profile={data} />;
}

function Case({ profile }: { profile: CaseProfile }): ReactNode {
  const { case: one, requirements, steps, allowed } = profile;
  const [taking, setTaking] = useState<Step>();
  const steppable = STEPS.filter((step) => allowed.includes(step));
  return (
    <ConsolePage
      title={tc('console.verificationCase.title', {
        name: caseName(one.number),
        workspace: one.tenantName,
      })}
    >
      <p>
        <TextLink to={`${consoleBase}/verification`}>
          {tc('console.verificationCase.back')}
        </TextLink>
      </p>
      <InlineAlert tone="info" title={tc('console.verification.notRegulatory')}>
        {tc('console.verification.notRegulatoryHint')}
      </InlineAlert>
      {one.tenantState === 'closed' && (
        <InlineAlert tone="warning" title={tc('console.verificationCase.workspaceClosed')} />
      )}
      <Facts one={one} />
      {steppable.length > 0 && (
        <section className="stack" aria-labelledby="case-steps">
          <h2 id="case-steps">{tc('console.verificationCase.nextSteps')}</h2>
          <div className="cluster">
            {steppable.map((step) => (
              <Button
                key={step}
                variant={
                  step === 'rejected' ? 'danger' : step === 'verified' ? 'primary' : 'secondary'
                }
                onClick={() => {
                  setTaking(step);
                }}
              >
                {tc(`console.verificationCase.step.${step}`)}
              </Button>
            ))}
          </div>
        </section>
      )}
      <section className="stack" aria-labelledby="case-requirements">
        <h2 id="case-requirements">{tc('console.verificationCase.asks')}</h2>
        {requirements.length === 0 ? (
          <p>{tc('console.verificationCase.asksNothing')}</p>
        ) : (
          <ul className="stack">
            {requirements.map((requirement) => (
              <li key={requirement.id}>
                <strong>{requirement.name}</strong>
                <br />
                {requirement.description}
                <br />
                <small>{askedOf(requirement)}</small>
              </li>
            ))}
          </ul>
        )}
      </section>
      <section className="stack" aria-labelledby="case-history">
        <h2 id="case-history">{tc('console.verificationCase.history')}</h2>
        <ol className="stack">
          {[...steps].reverse().map((step) => (
            <StepItem key={step.id} step={step} />
          ))}
        </ol>
      </section>
      <Dialog
        title={taking ? tc(`console.verificationCase.step.${taking}`) : ''}
        isOpen={taking !== undefined}
        onOpenChange={(isOpen) => {
          if (!isOpen) setTaking(undefined);
        }}
      >
        {(close) => taking && <StepForm one={one} step={taking} onDone={close} />}
      </Dialog>
    </ConsolePage>
  );
}

function Facts({ one }: { one: CaseEntry }): ReactNode {
  return (
    <DescriptionList
      items={[
        { label: tc('console.registers.status'), value: <CaseStatus status={one.status} /> },
        { label: tc('console.verificationCase.workspace'), value: one.tenantName },
        { label: tc('console.verification.organizerType'), value: one.organizerTypeName },
        { label: tc('console.feature.countryCode'), value: one.country },
        {
          label: tc('console.feature.planReference'),
          value: one.planReference ?? tc('console.verificationCase.noPlan'),
        },
        {
          label: tc('console.verification.sellsTickets'),
          value: tc(
            one.sellsTickets ? 'console.verificationCase.yes' : 'console.verificationCase.no',
          ),
        },
        {
          label: tc('console.verificationCase.reviewer'),
          value: one.assignedName ?? tc('console.verificationCase.nobody'),
        },
        { label: tc('console.verificationCase.openedAt'), value: <Moment at={one.openedAt} /> },
        {
          label: tc('console.verificationCase.submitted'),
          value: one.submittedAt ? (
            <Moment at={one.submittedAt} />
          ) : (
            tc('console.verificationCase.notYet')
          ),
        },
        ...(one.decidedAt
          ? [
              {
                label: tc('console.verificationCase.decidedAt'),
                value: <Moment at={one.decidedAt} />,
              },
            ]
          : []),
        ...(one.status === 'verified' || one.status === 'expired'
          ? [
              {
                label: tc('console.verificationCase.expiresAt'),
                value: one.expiresAt ? (
                  <Moment at={one.expiresAt} />
                ) : (
                  tc('console.verificationCase.noExpiry')
                ),
              },
            ]
          : []),
      ]}
    />
  );
}

/** One step taken, with who took it, when, and what they wrote. */
function StepItem({ step }: { step: CaseStepEntry }): ReactNode {
  const by = step.by ?? tc('console.audit.server');
  return (
    <li className="stack">
      <span>
        <strong>
          {knownText(`console.verificationCase.action.${step.action}`, {
            by,
            reviewer: step.assignedName ?? tc('console.verificationCase.nobody'),
          }) ?? tc('console.audit.action.other')}
        </strong>{' '}
        <Moment at={step.at} />
      </span>
      <span>
        {tc('console.verificationCase.statusNow', {
          status: knownText(`console.verificationCase.status.${step.toStatus}`) ?? step.toStatus,
        })}
      </span>
      {step.reason && (
        <span>{tc('console.verificationCase.reasonWas', { reason: step.reason })}</span>
      )}
      {step.evidence && (
        <span>{tc('console.verificationCase.evidenceWas', { evidence: step.evidence })}</span>
      )}
      {step.expiresAt && (
        <span>
          {tc('console.verificationCase.expiresFrom')} <Moment at={step.expiresAt} />
        </span>
      )}
    </li>
  );
}

/** Takes one step. The case's version goes with it, so a step on a changed case is refused. */
function StepForm({
  one,
  step,
  onDone,
}: {
  one: CaseEntry;
  step: Step;
  onDone: () => void;
}): ReactNode {
  const { person } = useConsole();
  const timeZone = useOwnTimeZone();
  const { run, isBusy, problem, identity } = useChange();
  const [assignee, setAssignee] = useState(one.assignedTo ?? '');
  const [reason, setReason] = useState('');
  const [evidence, setEvidence] = useState('');
  const [day, setDay] = useState('');
  const [fault, setFault] = useState<string>();
  const reviewers = useQuery({
    ...verificationReviewersQuery(person),
    enabled: step === 'assigned',
  });
  const tomorrow = today(timeZone).add({ days: 1 }).toString();
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const expiresAt = step === 'verified' && day ? dayStart(day, timeZone) : undefined;
        const missing =
          NEEDS_EVIDENCE.includes(step) && !evidence.trim()
            ? 'console.verificationCase.missing.evidence'
            : step === 'verified' && day && !expiresAt
              ? 'console.verificationCase.missing.day'
              : NEEDS_REASON.includes(step) && !reason.trim()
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
                apiSend('post', ['/api/v1/staff/verification/cases/{id}/steps', one.id], {
                  version: one.version,
                  step,
                  assigneeId: step === 'assigned' ? assignee || null : null,
                  reason: reason.trim() || null,
                  evidence: evidence.trim() || null,
                  expiresAt: expiresAt ?? null,
                }),
              setFault,
            ),
          () => tc(`console.verificationCase.done.${step}`, { name: caseName(one.number) }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <p>{tc(`console.verificationCase.hint.${step}`)}</p>
      {step === 'assigned' &&
        (!reviewers.data ? (
          <Waiting
            error={reviewers.error}
            onRetry={() => {
              void reviewers.refetch();
            }}
          />
        ) : (
          <div className="field">
            <label className="field-label" htmlFor="case-assignee">
              {tc('console.verificationCase.reviewer')}
            </label>
            <select
              id="case-assignee"
              className="select"
              value={assignee}
              onChange={(event) => {
                setAssignee(event.target.value);
              }}
            >
              <option value="">{tc('console.verificationCase.nobody')}</option>
              {reviewers.data.items.map((reviewer) => (
                <option key={reviewer.id} value={reviewer.id}>
                  {reviewer.name}
                </option>
              ))}
            </select>
          </div>
        ))}
      {NEEDS_EVIDENCE.includes(step) && (
        <div className="field">
          <label className="field-label" htmlFor="case-evidence">
            {tc(
              step === 'received'
                ? 'console.verificationCase.received'
                : 'console.verificationCase.checked',
            )}
          </label>
          <p className="field-description" id="case-evidence-hint">
            {tc('console.verificationCase.evidenceHint')}
          </p>
          <textarea
            id="case-evidence"
            className="input"
            maxLength={2000}
            rows={4}
            aria-describedby="case-evidence-hint"
            value={evidence}
            onChange={(event) => {
              setEvidence(event.target.value);
            }}
          />
        </div>
      )}
      {step === 'verified' && (
        <div className="field">
          <label className="field-label" htmlFor="case-expiry">
            {tc('console.verificationCase.expiryDay')}
          </label>
          <p className="field-description" id="case-expiry-hint">
            {tc('console.verificationCase.expiryHint')}
          </p>
          <input
            id="case-expiry"
            className="input"
            type="date"
            min={tomorrow}
            aria-describedby="case-expiry-hint"
            value={day}
            onChange={(event) => {
              setDay(event.target.value);
            }}
          />
        </div>
      )}
      <ReasonInput id="case-step-reason" value={reason} onChange={setReason} />
      <div className="cluster">
        <Button
          type="submit"
          variant={step === 'rejected' ? 'danger' : 'primary'}
          isPending={isBusy}
          pendingLabel={tc('console.change.saving')}
        >
          {tc(`console.verificationCase.step.${step}`)}
        </Button>
        <Button variant="secondary" onClick={onDone}>
          {t('actions.cancel')}
        </Button>
      </div>
      {identity}
    </form>
  );
}
