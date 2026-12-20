import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useRef, useState, type ReactNode } from 'react';

import { ApiError, apiSend } from '../../../shared/api/client';
import { ta } from '../../../shared/i18n/account';
import { Button } from '../../../shared/ui/button';
import { DescriptionList } from '../../../shared/ui/description-list';
import { ConfirmDialog, Dialog } from '../../../shared/ui/dialog';
import { StatusBadge } from '../../../shared/ui/status-badge';
import { showToast } from '../../../shared/ui/toast';
import { useAccount } from '../account-area';
import { Problem, useAttempt } from '../problem';
import { browserName } from './browser';
import { Moment, useMoments } from './moment';
import { devicesQuery, securityKey, sessionsQuery, type Device, type Session } from './queries';
import { RenameForm } from './rename-form';
import { Waiting } from './waiting';

/** A change that asks first. */
interface Question {
  title: string;
  text: string;
  confirmLabel: string;
  /** Tells the button that shows it is under way: an id, or a name of its own. */
  key: string;
  request: () => Promise<void>;
  /** What to say once it is done. Without it, the session of this page ends too. */
  done?: string;
}

/** What each button in the list needs. */
interface Asking {
  ask: (question: Question) => void;
  busy: string | undefined;
}

/** It has gone already, which is what was asked for. */
async function unlessGone(request: Promise<void>): Promise<void> {
  try {
    await request;
  } catch (reason) {
    if (!(reason instanceof ApiError && reason.status === 404)) throw reason;
  }
}

/**
 * The browsers a person has signed in with, and the sessions open in each. The two lists
 * are read at slightly different moments, so a session may name a browser that is not in
 * the other one yet. It is then shown by itself, as are sessions without a browser.
 */
export function DeviceList(): ReactNode {
  const { id } = useAccount();
  const client = useQueryClient();
  const devices = useQuery(devicesQuery(id));
  const sessions = useQuery(sessionsQuery(id));
  const { error, attempt } = useAttempt();
  const heading = useRef<HTMLHeadingElement>(null);
  const [question, setQuestion] = useState<Question>();
  const [isAsking, setAsking] = useState(false);
  const [busy, setBusy] = useState<string>();
  const [renamed, setRenamed] = useState<Device>();

  const refresh = () => client.invalidateQueries({ queryKey: securityKey(id) });
  const asking: Asking = {
    busy,
    ask: (next) => {
      if (busy !== undefined) return;
      setQuestion(next);
      setAsking(true);
    },
  };
  const carryOut = async ({ key, request, done }: Question) => {
    setBusy(key);
    await attempt(async () => {
      await request();
      if (done === undefined) {
        // A full load leaves nothing of the person in this page's memory.
        window.location.assign('/sign-in');
        return;
      }
      await refresh();
      showToast(done, 'success');
      // The button that was pressed may be gone.
      heading.current?.focus();
    });
    setBusy(undefined);
  };

  const missing = devices.data ? sessions : devices;
  return (
    <section className="stack" aria-labelledby="devices-title">
      <h2 id="devices-title" ref={heading} tabIndex={-1}>
        {ta('account.devices.title')}
      </h2>
      <p>{ta('account.devices.lead')}</p>
      {error !== undefined && <Problem error={error} />}
      {devices.data && sessions.data ? (
        <Lists
          devices={devices.data.items}
          sessions={sessions.data.items}
          onRename={setRenamed}
          {...asking}
        />
      ) : (
        <Waiting
          error={missing.error}
          onRetry={() => {
            void missing.refetch();
          }}
        />
      )}
      <ConfirmDialog
        title={question?.title ?? ''}
        confirmLabel={question?.confirmLabel ?? ''}
        isOpen={isAsking}
        onOpenChange={setAsking}
        onConfirm={() => {
          if (question) void carryOut(question);
        }}
      >
        {question?.text}
      </ConfirmDialog>
      <Dialog
        title={ta('account.devices.renameTitle')}
        isOpen={renamed !== undefined}
        onOpenChange={() => {
          setRenamed(undefined);
        }}
      >
        {renamed && (
          <RenameForm
            device={renamed}
            onSaved={async () => {
              await refresh();
              setRenamed(undefined);
              showToast(ta('account.devices.renamed'), 'success');
            }}
          />
        )}
      </Dialog>
    </section>
  );
}

function Lists({
  devices,
  sessions,
  onRename,
  ...asking
}: Asking & {
  devices: readonly Device[];
  sessions: readonly Session[];
  onRename: (device: Device) => void;
}): ReactNode {
  const known = new Set(devices.map((device) => device.id));
  const others = sessions.filter((session) => !session.current);
  return (
    <>
      <ul className="register-cards">
        {devices.map((device) => (
          <DeviceCard
            key={device.id}
            device={device}
            sessions={sessions.filter((session) => session.deviceId === device.id)}
            onRename={onRename}
            {...asking}
          />
        ))}
        {sessions
          .filter((session) => !session.deviceId || !known.has(session.deviceId))
          .map((session) => (
            <li key={session.id} className="register-card">
              <div className="cluster">
                <h3>{session.deviceName ?? browserName(session)}</h3>
                {session.current && <ThisBrowser />}
              </div>
              <SessionFacts session={session} {...asking} />
            </li>
          ))}
      </ul>
      <div className="cluster">
        {others.length > 0 && (
          <Button
            variant="secondary"
            isPending={asking.busy === 'others'}
            onClick={() => {
              asking.ask({
                title: ta('account.devices.othersTitle'),
                text: ta('account.devices.othersText', { count: others.length }),
                confirmLabel: ta('account.devices.othersConfirm'),
                key: 'others',
                request: () => apiSend('delete', '/api/v1/sessions/others'),
                done: ta('account.devices.othersDone'),
              });
            }}
          >
            {ta('account.devices.others')}
          </Button>
        )}
        <Button
          variant="secondary"
          isPending={asking.busy === 'all'}
          onClick={() => {
            asking.ask({
              title: ta('account.devices.allTitle'),
              text: ta('account.devices.allText'),
              confirmLabel: ta('account.devices.all'),
              key: 'all',
              request: () => apiSend('delete', '/api/v1/sessions'),
            });
          }}
        >
          {ta('account.devices.all')}
        </Button>
      </div>
    </>
  );
}

function ThisBrowser(): ReactNode {
  return <StatusBadge tone="success">{ta('account.devices.current')}</StatusBadge>;
}

function DeviceCard({
  device,
  sessions,
  onRename,
  ...asking
}: Asking & {
  device: Device;
  sessions: readonly Session[];
  onRename: (device: Device) => void;
}): ReactNode {
  const browser = browserName(device);
  const name = device.name ?? browser;
  return (
    <li className="register-card">
      <div className="cluster">
        <h3>{name}</h3>
        {device.current && <ThisBrowser />}
      </div>
      {device.name && <p className="muted">{browser}</p>}
      {sessions.map((session) => (
        <SessionFacts key={session.id} session={session} {...asking} />
      ))}
      {sessions.length === 0 && (
        <DescriptionList
          items={[
            { label: ta('account.devices.state'), value: ta('account.devices.notSignedIn') },
            {
              label: ta('account.devices.lastSignIn'),
              value: <Moment at={device.lastSignedInAt} />,
            },
          ]}
        />
      )}
      <div className="cluster">
        <Button
          variant="secondary"
          aria-label={ta('account.devices.renameNamed', { name })}
          onClick={() => {
            onRename(device);
          }}
        >
          {ta('account.devices.rename')}
        </Button>
        <Button
          variant="secondary"
          aria-label={ta('account.devices.removeNamed', { name })}
          isPending={asking.busy === device.id}
          onClick={() => {
            asking.ask({
              title: ta('account.devices.removeTitle', { name }),
              text: ta(
                device.current ? 'account.devices.removeHereText' : 'account.devices.removeText',
              ),
              confirmLabel: ta('account.devices.remove'),
              key: device.id,
              request: () =>
                unlessGone(apiSend('delete', ['/api/v1/account/devices/{id}', device.id])),
              ...(device.current ? {} : { done: ta('account.devices.removed', { name }) }),
            });
          }}
        >
          {ta('account.devices.remove')}
        </Button>
      </div>
    </li>
  );
}

/** One session, with a way to end it. This page's own ends with "Sign out" at the top. */
function SessionFacts({ session, ask, busy }: Asking & { session: Session }): ReactNode {
  const moments = useMoments();
  const name = session.deviceName ?? browserName(session);
  return (
    <>
      <DescriptionList
        items={[
          { label: ta('account.devices.since'), value: <Moment at={session.createdAt} /> },
          {
            label: ta('account.devices.lastUsed'),
            value: session.current ? ta('account.devices.now') : <Moment at={session.lastUsedAt} />,
          },
        ]}
      />
      {!session.current && (
        <div>
          <Button
            variant="secondary"
            aria-label={ta('account.devices.endNamed', {
              name,
              since: moments(session.createdAt),
            })}
            isPending={busy === session.id}
            onClick={() => {
              ask({
                title: ta('account.devices.endTitle', { name }),
                text: ta('account.devices.endText'),
                confirmLabel: ta('account.signOut'),
                key: session.id,
                request: () => unlessGone(apiSend('delete', ['/api/v1/sessions/{id}', session.id])),
                done: ta('account.devices.ended', { name }),
              });
            }}
          >
            {ta('account.signOut')}
          </Button>
        </div>
      )}
    </>
  );
}
