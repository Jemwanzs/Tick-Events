import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';
import { useParams } from 'react-router';
import * as v from 'valibot';

import { ApiError, apiSend } from '../../shared/api/client';
import { TextAreaField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { requiredText } from '../../shared/forms/schemas';
import { t } from '../../shared/i18n';
import { ta } from '../../shared/i18n/account';
import { PageHeader } from '../../shared/layout/page-header';
import { NotFoundPage } from '../../shared/not-found-page';
import { Main } from '../../shared/page';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { Dialog } from '../../shared/ui/dialog';
import { InlineAlert } from '../../shared/ui/status';
import { StatusBadge } from '../../shared/ui/status-badge';
import { showToast } from '../../shared/ui/toast';
import { Problem, useAttempt } from '../account/problem';
import { Moment } from '../account/security/moment';
import { Waiting } from '../account/security/waiting';
import { useAccount } from '../account/use-account';
import { LONGEST_MESSAGE } from './new-case-page';
import { ownCaseQuery, supportKey, type OwnCase, type OwnCaseBody } from './queries';
import { categoryText, reference, statusText, statusTone } from './words';

/** One of the person's cases: its messages, a reply, and closing it (D-329). */
export function CasePage(): ReactNode {
  const { id: person } = useAccount();
  const { id = '' } = useParams();
  const { data, error, refetch } = useQuery(ownCaseQuery(person, id));
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  if (!data) {
    const title = ta('account.support.title');
    return (
      <Main title={t('page.title', { page: title, product: t('product') })}>
        <div className="stack measure">
          <PageHeader title={title} />
          <Waiting
            error={error}
            onRetry={() => {
              void refetch();
            }}
          />
        </div>
      </Main>
    );
  }
  return <Case body={data} />;
}

function Case({ body }: { body: OwnCaseBody }): ReactNode {
  const { case: one, messages } = body;
  const title = ta('account.support.caseTitle', {
    reference: reference(one.number),
    subject: one.subject,
  });
  const closed = one.status === 'closed';
  return (
    <Main title={t('page.title', { page: title, product: t('product') })}>
      <div className="stack measure">
        <PageHeader
          title={title}
          crumbs={[{ label: ta('account.support.title'), to: '/account/support' }]}
          actions={closed ? undefined : <CloseCase one={one} />}
        />
        <Facts one={one} />
        {one.status === 'resolved' && (
          <InlineAlert tone="success" title={ta('account.support.case.resolved')}>
            {one.resolution && <p className="message-body">{one.resolution}</p>}
            <p>{ta('account.support.case.resolvedHint')}</p>
          </InlineAlert>
        )}
        {closed && (
          <InlineAlert tone="info" title={ta('account.support.case.closed')}>
            <p>{ta('account.support.case.closedHint')}</p>
          </InlineAlert>
        )}
        <section className="stack" aria-labelledby="case-messages">
          <h2 id="case-messages">{ta('account.support.case.messages')}</h2>
          <ol className="activity">
            {messages.map((message) => (
              <li key={message.id}>
                <span>
                  <strong>
                    {message.fromStaff
                      ? ta('account.support.case.support')
                      : ta('account.support.case.you')}
                  </strong>{' '}
                  <span className="muted">
                    <Moment at={message.sentAt} />
                  </span>
                </span>
                <p className="message-body">{message.body}</p>
              </li>
            ))}
          </ol>
        </section>
        {!closed && <Reply one={one} />}
      </div>
    </Main>
  );
}

function Facts({ one }: { one: OwnCase }): ReactNode {
  const workspace = one.workspaceId
    ? (one.workspaceName ?? ta('account.support.case.formerWorkspace'))
    : ta('account.support.case.noWorkspace');
  return (
    <DescriptionList
      items={[
        {
          label: ta('account.support.case.status'),
          value: <StatusBadge tone={statusTone(one.status)}>{statusText(one.status)}</StatusBadge>,
        },
        { label: ta('account.support.case.category'), value: categoryText(one.category) },
        { label: ta('account.support.case.workspace'), value: workspace },
        { label: ta('account.support.case.opened'), value: <Moment at={one.openedAt} /> },
        { label: ta('account.support.lastChange'), value: <Moment at={one.updatedAt} /> },
      ]}
    />
  );
}

/** Problems the API may give that this page explains itself. */
function knownProblem(reason: unknown): string | undefined {
  if (!(reason instanceof ApiError)) return undefined;
  if (reason.code === 'STALE_VERSION') return ta('account.support.problems.stale');
  if (reason.fields.some(({ field, code }) => field === 'status' && code === 'CLOSED')) {
    return ta('account.support.problems.closed');
  }
  return undefined;
}

/** Writes again. The case's version goes with it, so a reply to a changed case is refused. */
function Reply({ one }: { one: OwnCase }): ReactNode {
  const { id: person } = useAccount();
  const client = useQueryClient();
  const { error, attempt } = useAttempt();
  const [known, setKnown] = useState<string>();
  const form = useSchemaForm(
    v.object({ body: requiredText(ta('account.support.problems.body'), LONGEST_MESSAGE) }),
    { body: '' },
  );
  return (
    <Form
      form={form}
      onValid={({ body }) =>
        attempt(async () => {
          setKnown(undefined);
          try {
            await apiSend('post', ['/api/v1/support/cases/{id}/messages', one.id], {
              version: one.version,
              body,
            });
          } catch (reason) {
            const explained = knownProblem(reason);
            if (explained === undefined) throw reason;
            // What was written stays in the field; the case shows what changed.
            setKnown(explained);
            void client.invalidateQueries({ queryKey: supportKey(person) });
            return;
          }
          form.reset();
          showToast(ta('account.support.case.sent'), 'success');
          await client.invalidateQueries({ queryKey: supportKey(person) });
        })
      }
    >
      <TextAreaField
        name="body"
        label={ta('account.support.case.reply')}
        description={
          one.status === 'resolved'
            ? ta('account.support.case.resolvedHint')
            : ta('account.support.open.bodyHint')
        }
        maxLength={LONGEST_MESSAGE}
      />
      {known && <InlineAlert tone="warning" title={known} announce />}
      {error !== undefined && <Problem error={error} />}
      <div className="cluster">
        <Button
          type="submit"
          isPending={form.formState.isSubmitting}
          pendingLabel={ta('account.support.case.sending')}
        >
          {ta('account.support.case.send')}
        </Button>
      </div>
    </Form>
  );
}

/** Closes the case once the person needs nothing more. Asks first, since it cannot be undone. */
function CloseCase({ one }: { one: OwnCase }): ReactNode {
  const { id: person } = useAccount();
  const client = useQueryClient();
  const [isOpen, setOpen] = useState(false);
  const [busy, setBusy] = useState(false);
  const { error, attempt } = useAttempt();
  const [known, setKnown] = useState<string>();
  return (
    <>
      <Button
        variant="secondary"
        onClick={() => {
          setOpen(true);
        }}
      >
        {ta('account.support.case.close')}
      </Button>
      <Dialog title={ta('account.support.case.close')} isOpen={isOpen} onOpenChange={setOpen}>
        {(close) => (
          <div className="stack">
            <p>{ta('account.support.case.closeHint')}</p>
            {known && <InlineAlert tone="warning" title={known} announce />}
            {error !== undefined && <Problem error={error} />}
            <div className="cluster">
              <Button
                isPending={busy}
                pendingLabel={ta('account.support.case.closing')}
                onClick={() => {
                  setBusy(true);
                  setKnown(undefined);
                  void attempt(async () => {
                    try {
                      await apiSend('post', ['/api/v1/support/cases/{id}/close', one.id], {
                        version: one.version,
                      });
                    } catch (reason) {
                      const explained = knownProblem(reason);
                      if (explained === undefined) throw reason;
                      setKnown(explained);
                      void client.invalidateQueries({ queryKey: supportKey(person) });
                      return;
                    }
                    showToast(
                      ta('account.support.case.closedDone', { reference: reference(one.number) }),
                      'success',
                    );
                    close();
                    await client.invalidateQueries({ queryKey: supportKey(person) });
                  }).finally(() => {
                    setBusy(false);
                  });
                }}
              >
                {ta('account.support.case.close')}
              </Button>
              <Button variant="secondary" onClick={close}>
                {t('actions.cancel')}
              </Button>
            </div>
          </div>
        )}
      </Dialog>
    </>
  );
}
