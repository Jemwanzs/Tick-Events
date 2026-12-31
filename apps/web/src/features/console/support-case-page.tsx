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
import { Moment } from '../account/security/moment';
import { Waiting } from '../account/security/waiting';
import { consoleBase } from './console-area';
import { ConsolePage, NotAllowed } from './console-page';
import {
  supportAgentsQuery,
  supportCaseQuery,
  type SupportCaseEntry,
  type SupportEventEntry,
  type SupportProfile,
} from './queries';
import { ConsoleUnread } from './refusal';
import { ReasonInput } from './register-form';
import {
  SUPPORT_MANAGE,
  SUPPORT_PRIORITIES,
  SupportStatus,
  supportCategory,
  supportName,
  supportPriority,
} from './support-page';
import { useChange } from './use-change';
import { useConsole } from './use-console';
import { orFault } from './verification-page';

/** The steps staff take on a case besides replying and writing notes, in a usual order (D-329). */
const STEPS = [
  'started',
  'assigned',
  'awaiting_customer',
  'awaiting_review',
  'resolved',
  'reopened',
  'priority',
  'closed',
] as const;
type Step = (typeof STEPS)[number];

/** The longest message, note or resolution the API takes. */
const LONGEST_MESSAGE = 5000;
const LONGEST_RESOLUTION = 2000;

/** A refused field in words. */
function supportProblem(refused: ApiError): string {
  const [first] = refused.fields;
  const field = first?.field ?? '';
  const code = first?.code ?? '';
  return (
    knownText(`console.support.problems.${field}.${code}`) ??
    knownText(`console.registers.problems.${code}`) ??
    tc('console.change.problems.NOT_VALID')
  );
}

/** One support case: what the person wrote, the replies, internal notes and every step. */
export function SupportCasePage(): ReactNode {
  const { may, person } = useConsole();
  const { id = '' } = useParams();
  const allowed = may(SUPPORT_MANAGE);
  const { data, error, refetch } = useQuery({ ...supportCaseQuery(person, id), enabled: allowed });
  if (!allowed) {
    return (
      <ConsolePage title={tc('console.menu.support')}>
        <NotAllowed />
      </ConsolePage>
    );
  }
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    return (
      <ConsolePage title={tc('console.menu.support')}>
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

function Case({ profile }: { profile: SupportProfile }): ReactNode {
  const { case: one, messages, notes, events, allowed } = profile;
  const [taking, setTaking] = useState<Step>();
  const steppable = STEPS.filter((step) => allowed.includes(step));
  const closed = one.status === 'closed';
  return (
    <ConsolePage
      title={tc('console.support.title', { name: supportName(one.number), subject: one.subject })}
    >
      <p>
        <TextLink to={`${consoleBase}/support`}>{tc('console.support.back')}</TextLink>
      </p>
      <Facts one={one} />
      {steppable.length > 0 && (
        <section className="stack" aria-labelledby="support-steps">
          <h2 id="support-steps">{tc('console.support.nextSteps')}</h2>
          <div className="cluster">
            {steppable.map((step) => (
              <Button
                key={step}
                variant={
                  step === 'closed' ? 'danger' : step === 'resolved' ? 'primary' : 'secondary'
                }
                onClick={() => {
                  setTaking(step);
                }}
              >
                {tc(`console.support.step.${step}`)}
              </Button>
            ))}
          </div>
        </section>
      )}
      <section className="stack" aria-labelledby="support-messages">
        <h2 id="support-messages">{tc('console.support.messages')}</h2>
        <p>{tc('console.support.messagesLead')}</p>
        <ol className="activity">
          {messages.map((message) => (
            <li key={message.id}>
              <span>
                <strong>
                  {message.fromStaff
                    ? tc('console.support.fromStaff', { name: message.authorName })
                    : message.authorName}
                </strong>{' '}
                <span className="muted">
                  <Moment at={message.sentAt} />
                </span>
              </span>
              <p className="message-body">{message.body}</p>
            </li>
          ))}
        </ol>
        {closed ? (
          <p>{tc('console.support.closedNoReply')}</p>
        ) : (
          <ReplyForm key={one.id} one={one} />
        )}
      </section>
      <section className="stack" aria-labelledby="support-notes">
        <h2 id="support-notes">{tc('console.support.notes')}</h2>
        <InlineAlert tone="warning" title={tc('console.support.notesInternal')} />
        {notes.length === 0 ? (
          <p>{tc('console.support.noNotes')}</p>
        ) : (
          <ol className="activity">
            {notes.map((note) => (
              <li key={note.id}>
                <span>
                  <strong>{note.authorName}</strong>{' '}
                  <span className="muted">
                    <Moment at={note.writtenAt} />
                  </span>
                </span>
                <p className="message-body">{note.body}</p>
              </li>
            ))}
          </ol>
        )}
        <NoteForm key={one.id} one={one} />
      </section>
      <section className="stack" aria-labelledby="support-history">
        <h2 id="support-history">{tc('console.support.history')}</h2>
        <ol className="stack">
          {[...events].reverse().map((event) => (
            <EventItem key={event.id} event={event} />
          ))}
        </ol>
      </section>
      <Dialog
        title={taking ? tc(`console.support.step.${taking}`) : ''}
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

function workspaceText(one: SupportCaseEntry): string {
  if (!one.workspaceId) return tc('console.support.noWorkspace');
  const name = one.workspaceName ?? tc('console.support.noWorkspace');
  const state = one.workspaceState && knownText(`console.tenants.state.${one.workspaceState}`);
  return state ? tc('console.support.workspaceIn', { name, state }) : name;
}

function Facts({ one }: { one: SupportCaseEntry }): ReactNode {
  return (
    <DescriptionList
      items={[
        { label: tc('console.registers.status'), value: <SupportStatus status={one.status} /> },
        { label: tc('console.support.priority'), value: supportPriority(one.priority) },
        { label: tc('console.support.category'), value: supportCategory(one.category) },
        { label: tc('console.support.requester'), value: one.requesterName },
        { label: tc('console.support.workspace'), value: workspaceText(one) },
        {
          label: tc('console.support.agent'),
          value: one.assignedName ?? tc('console.support.nobody'),
        },
        { label: tc('console.support.opened'), value: <Moment at={one.openedAt} /> },
        { label: tc('console.support.updated'), value: <Moment at={one.updatedAt} /> },
        ...(one.resolvedAt
          ? [{ label: tc('console.support.resolvedAt'), value: <Moment at={one.resolvedAt} /> }]
          : []),
        ...(one.resolution
          ? [
              {
                label: tc('console.support.resolution'),
                value: <span className="message-body">{one.resolution}</span>,
              },
            ]
          : []),
        ...(one.closedAt
          ? [{ label: tc('console.support.closedAt'), value: <Moment at={one.closedAt} /> }]
          : []),
      ]}
    />
  );
}

/** One step taken, with who took it, when, and why. Message text is never part of it. */
function EventItem({ event }: { event: SupportEventEntry }): ReactNode {
  return (
    <li className="stack">
      <span>
        <strong>
          {knownText(`console.support.action.${event.action}`, {
            by: event.by,
            agent: event.assignedName ?? tc('console.support.nobody'),
            from: event.fromPriority ? supportPriority(event.fromPriority) : '',
            to: event.toPriority ? supportPriority(event.toPriority) : '',
          }) ?? tc('console.audit.action.other')}
        </strong>{' '}
        <Moment at={event.at} />
      </span>
      <span>
        {tc('console.support.statusNow', {
          status: knownText(`console.support.status.${event.toStatus}`) ?? event.toStatus,
        })}
      </span>
      {event.reason && <span>{tc('console.support.reasonWas', { reason: event.reason })}</span>}
    </li>
  );
}

/** Takes one step. The case's version goes with it, so a step on a changed case is refused. */
function StepForm({
  one,
  step,
  onDone,
}: {
  one: SupportCaseEntry;
  step: Step;
  onDone: () => void;
}): ReactNode {
  const { person } = useConsole();
  const { run, isBusy, problem, identity } = useChange();
  const [agent, setAgent] = useState(one.assignedTo ?? '');
  const [priority, setPriority] = useState(one.priority);
  const [resolution, setResolution] = useState('');
  const [reason, setReason] = useState('');
  const [fault, setFault] = useState<string>();
  const agents = useQuery({ ...supportAgentsQuery(person), enabled: step === 'assigned' });
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        const missing =
          step === 'resolved' && !resolution.trim()
            ? 'console.support.problems.resolution.REQUIRED'
            : step === 'closed' && !reason.trim()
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
                apiSend('post', ['/api/v1/staff/support/cases/{id}/steps', one.id], {
                  version: one.version,
                  step,
                  assigneeId: step === 'assigned' ? agent || null : null,
                  priority: step === 'priority' ? priority : null,
                  resolution: step === 'resolved' ? resolution.trim() : null,
                  reason: reason.trim() || null,
                }),
              setFault,
              supportProblem,
            ),
          () => tc(`console.support.done.${step}`, { name: supportName(one.number) }),
        ).then((done) => {
          if (done) onDone();
        });
      }}
    >
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <p>{tc(`console.support.hint.${step}`)}</p>
      {step === 'assigned' &&
        (!agents.data ? (
          <Waiting
            error={agents.error}
            onRetry={() => {
              void agents.refetch();
            }}
          />
        ) : (
          <div className="field">
            <label className="field-label" htmlFor="support-agent">
              {tc('console.support.agent')}
            </label>
            <select
              id="support-agent"
              className="select"
              value={agent}
              onChange={(event) => {
                setAgent(event.target.value);
              }}
            >
              <option value="">{tc('console.support.nobody')}</option>
              {agents.data.items.map((one) => (
                <option key={one.id} value={one.id}>
                  {one.name}
                </option>
              ))}
            </select>
          </div>
        ))}
      {step === 'priority' && (
        <div className="field">
          <label className="field-label" htmlFor="support-priority">
            {tc('console.support.priority')}
          </label>
          <select
            id="support-priority"
            className="select"
            value={priority}
            onChange={(event) => {
              setPriority(event.target.value);
            }}
          >
            {SUPPORT_PRIORITIES.map((choice) => (
              <option key={choice} value={choice}>
                {tc(`console.support.priority.${choice}`)}
              </option>
            ))}
          </select>
        </div>
      )}
      {step === 'resolved' && (
        <div className="field">
          <label className="field-label" htmlFor="support-resolution">
            {tc('console.support.resolution')}
          </label>
          <p className="field-description" id="support-resolution-hint">
            {tc('console.support.resolutionHint')}
          </p>
          <textarea
            id="support-resolution"
            className="input"
            maxLength={LONGEST_RESOLUTION}
            rows={4}
            aria-describedby="support-resolution-hint"
            value={resolution}
            onChange={(event) => {
              setResolution(event.target.value);
            }}
          />
        </div>
      )}
      <ReasonInput id="support-step-reason" value={reason} onChange={setReason} />
      <div className="cluster">
        <Button
          type="submit"
          variant={step === 'closed' ? 'danger' : 'primary'}
          isPending={isBusy}
          pendingLabel={tc('console.change.saving')}
        >
          {tc(`console.support.step.${step}`)}
        </Button>
        <Button variant="secondary" onClick={onDone}>
          {t('actions.cancel')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

/** A reply the person reads, signed "Tick'Events support". What was written stays after a refusal. */
function ReplyForm({ one }: { one: SupportCaseEntry }): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const [body, setBody] = useState('');
  const [awaitCustomer, setAwaitCustomer] = useState(true);
  const [fault, setFault] = useState<string>();
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        if (!body.trim()) {
          setFault(tc('console.support.problems.body.REQUIRED'));
          return;
        }
        setFault(undefined);
        void run(
          () =>
            orFault(
              () =>
                apiSend('post', ['/api/v1/staff/support/cases/{id}/replies', one.id], {
                  version: one.version,
                  body,
                  awaitCustomer,
                }),
              setFault,
              supportProblem,
            ),
          () => tc('console.support.replied', { name: supportName(one.number) }),
        ).then((done) => {
          if (done) setBody('');
        });
      }}
    >
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <div className="field">
        <label className="field-label" htmlFor="support-reply">
          {tc('console.support.reply')}
        </label>
        <p className="field-description" id="support-reply-hint">
          {tc('console.support.replyHint')}
        </p>
        <textarea
          id="support-reply"
          className="input"
          maxLength={LONGEST_MESSAGE}
          rows={5}
          aria-describedby="support-reply-hint"
          value={body}
          onChange={(event) => {
            setBody(event.target.value);
          }}
        />
      </div>
      {one.status !== 'resolved' && (
        <div className="check-field">
          <input
            id="support-await"
            type="checkbox"
            className="checkbox"
            checked={awaitCustomer}
            onChange={(event) => {
              setAwaitCustomer(event.target.checked);
            }}
          />
          <label htmlFor="support-await">{tc('console.support.awaitCustomer')}</label>
        </div>
      )}
      <div className="cluster">
        <Button type="submit" isPending={isBusy} pendingLabel={tc('console.change.saving')}>
          {tc('console.support.send')}
        </Button>
      </div>
      {identity}
    </form>
  );
}

/** A note for staff only. The person never reads it, and no email mentions it. */
function NoteForm({ one }: { one: SupportCaseEntry }): ReactNode {
  const { run, isBusy, problem, identity } = useChange();
  const [body, setBody] = useState('');
  const [fault, setFault] = useState<string>();
  return (
    <form
      className="form"
      noValidate
      onSubmit={(event) => {
        event.preventDefault();
        if (!body.trim()) {
          setFault(tc('console.support.problems.body.REQUIRED'));
          return;
        }
        setFault(undefined);
        void run(
          () =>
            orFault(
              () => apiSend('post', ['/api/v1/staff/support/cases/{id}/notes', one.id], { body }),
              setFault,
              supportProblem,
            ),
          () => tc('console.support.noted', { name: supportName(one.number) }),
        ).then((done) => {
          if (done) setBody('');
        });
      }}
    >
      {problem}
      {fault && <InlineAlert tone="error" title={fault} announce />}
      <div className="field">
        <label className="field-label" htmlFor="support-note">
          {tc('console.support.note')}
        </label>
        <textarea
          id="support-note"
          className="input"
          maxLength={LONGEST_MESSAGE}
          rows={3}
          value={body}
          onChange={(event) => {
            setBody(event.target.value);
          }}
        />
      </div>
      <div className="cluster">
        <Button
          type="submit"
          variant="secondary"
          isPending={isBusy}
          pendingLabel={tc('console.change.saving')}
        >
          {tc('console.support.addNote')}
        </Button>
      </div>
      {identity}
    </form>
  );
}
