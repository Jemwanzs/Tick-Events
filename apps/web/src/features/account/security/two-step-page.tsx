import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';

import { ApiError, apiAsk, apiSend, type ApiBody } from '../../../shared/api/client';
import { ta } from '../../../shared/i18n/account';
import { Button } from '../../../shared/ui/button';
import { ConfirmDialog } from '../../../shared/ui/dialog';
import { InlineAlert } from '../../../shared/ui/status';
import { showToast } from '../../../shared/ui/toast';
import { useAccount } from '../account-area';
import { Problem, useAttempt } from '../problem';
import { AppSetup } from './app-setup';
import { CopyButton } from './copy-button';
import { useIdentityCheck } from './identity-check';
import { secondStepQuery, securityKey } from './queries';
import { Subpage } from './subpage';
import { Waiting } from './waiting';

/**
 * The secret and the codes are kept only here, while they are shown. They never reach
 * the address, the browser's storage or the cache of requests.
 */
type Step =
  { name: 'status' } | { name: 'app'; secret: string } | { name: 'codes'; codes: string[] };

type Status = ApiBody<'/api/v1/account/second-step'>;
/** What is being asked of the API. */
type Task = 'app' | 'codes' | 'off';

/** With this few recovery codes left, it is time to make new ones. */
const FEW = 3;

function hasCodes(body: { codes?: unknown }): boolean {
  return Array.isArray(body.codes) && body.codes.length > 0;
}

export function TwoStepPage(): ReactNode {
  const { id, email } = useAccount();
  const client = useQueryClient();
  const { confirmed, dialog } = useIdentityCheck();
  const [step, setStep] = useState<Step>({ name: 'status' });
  const toStatus = () => {
    setStep({ name: 'status' });
  };
  /** Brings the other lists up to date as well: some of these changes end sessions. */
  const refresh = () => client.invalidateQueries({ queryKey: securityKey(id) });
  const showCodes = (codes: string[]) => {
    void refresh();
    setStep({ name: 'codes', codes });
  };

  switch (step.name) {
    case 'app':
      return (
        <Subpage title={ta('account.app.title')} lead={ta('account.app.lead')}>
          <AppSetup
            email={email}
            secret={step.secret}
            onCode={async (code) => {
              const { codes } = await confirmed(() =>
                apiAsk('post', '/api/v1/account/second-step/confirm', hasCodes, { code }),
              );
              showCodes(codes);
            }}
            onBack={toStatus}
          />
          {dialog}
        </Subpage>
      );
    case 'codes':
      return (
        <Subpage title={ta('account.recovery.title')} lead={ta('account.recovery.lead')}>
          <ul className="recovery-codes">
            {step.codes.map((code) => (
              <li key={code}>{code}</li>
            ))}
          </ul>
          <p>{ta('account.recovery.once')}</p>
          <div className="cluster">
            <CopyButton text={step.codes.join('\n')}>{ta('account.recovery.copy')}</CopyButton>
            <Button onClick={toStatus}>{ta('account.recovery.saved')}</Button>
          </div>
        </Subpage>
      );
    case 'status':
      return (
        <Subpage title={ta('account.twoStep.title')} lead={ta('account.twoStep.lead')}>
          <StatusStep
            tasks={{
              app: async () => {
                const { secret } = await confirmed(() =>
                  apiAsk(
                    'post',
                    '/api/v1/account/second-step',
                    (body) => typeof body.secret === 'string' && body.secret !== '',
                  ),
                );
                setStep({ name: 'app', secret });
              },
              codes: async () => {
                const { codes } = await confirmed(() =>
                  apiAsk('post', '/api/v1/account/recovery-codes', hasCodes),
                );
                showCodes(codes);
              },
              off: async () => {
                await confirmed(() => apiSend('delete', '/api/v1/account/second-step'));
                await refresh();
                showToast(ta('account.twoStep.offDone'), 'success');
              },
            }}
          />
          {dialog}
        </Subpage>
      );
  }
}

/** Whether it is on, and what can be done about it. */
function StatusStep({ tasks }: { tasks: Record<Task, () => Promise<void>> }): ReactNode {
  const { id } = useAccount();
  const { data: status, error: loadError, refetch } = useQuery(secondStepQuery(id));
  const { error, attempt } = useAttempt();
  const [busy, setBusy] = useState<Task>();

  if (!status) {
    return (
      <Waiting
        error={loadError}
        onRetry={() => {
          void refetch();
        }}
      />
    );
  }
  const start = (task: Task) => {
    if (busy !== undefined) return;
    setBusy(task);
    void attempt(tasks[task]).finally(() => {
      setBusy(undefined);
    });
  };
  return (
    <>
      {error !== undefined && <TaskProblem error={error} />}
      {status.enabled ? (
        <WhenOn status={status} busy={busy} start={start} />
      ) : (
        <>
          <p>{ta('account.twoStep.need')}</p>
          <Button
            isPending={busy === 'app'}
            onClick={() => {
              start('app');
            }}
          >
            {ta('account.twoStep.start')}
          </Button>
        </>
      )}
    </>
  );
}

function TaskProblem({ error }: { error: unknown }): ReactNode {
  if (error instanceof ApiError && error.code === 'STAFF_ACCOUNT') {
    return (
      <InlineAlert tone="error" title={ta('account.twoStep.staff')} announce>
        {ta('account.twoStep.staffHint')}
      </InlineAlert>
    );
  }
  return <Problem error={error} />;
}

function WhenOn({
  status: { recoveryCodesLeft: left },
  busy,
  start,
}: {
  status: Status;
  busy: Task | undefined;
  start: (task: Task) => void;
}): ReactNode {
  const [asksOff, setAsksOff] = useState(false);
  return (
    <>
      <InlineAlert tone={left <= FEW ? 'warning' : 'success'} title={ta('account.twoStep.isOn')}>
        {ta('account.recovery.left', { left })}
      </InlineAlert>
      <ul className="register-cards">
        <li className="register-card">
          <h2>{ta('account.recovery.new')}</h2>
          <p>{ta('account.recovery.newHint')}</p>
          <div>
            <Button
              variant="secondary"
              isPending={busy === 'codes'}
              onClick={() => {
                start('codes');
              }}
            >
              {ta('account.recovery.make')}
            </Button>
          </div>
        </li>
        <li className="register-card">
          <h2>{ta('account.twoStep.move')}</h2>
          <p>{ta('account.twoStep.moveHint')}</p>
          <div>
            <Button
              variant="secondary"
              isPending={busy === 'app'}
              onClick={() => {
                start('app');
              }}
            >
              {ta('account.twoStep.moveStart')}
            </Button>
          </div>
        </li>
        <li className="register-card">
          <h2>{ta('account.twoStep.off')}</h2>
          <p>{ta('account.twoStep.offHint')}</p>
          <div>
            <Button
              variant="danger"
              isPending={busy === 'off'}
              onClick={() => {
                setAsksOff(true);
              }}
            >
              {ta('account.twoStep.turnOff')}
            </Button>
          </div>
        </li>
      </ul>
      <ConfirmDialog
        title={ta('account.twoStep.offTitle')}
        confirmLabel={ta('account.twoStep.turnOff')}
        isOpen={asksOff}
        onOpenChange={setAsksOff}
        onConfirm={() => {
          start('off');
        }}
      >
        {ta('account.twoStep.offHint')}
      </ConfirmDialog>
    </>
  );
}
