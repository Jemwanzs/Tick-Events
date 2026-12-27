import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useRef, useState, type ReactNode } from 'react';
import * as v from 'valibot';

import { ApiError, apiAsk, apiSend } from '../../../shared/api/client';
import { TextField } from '../../../shared/forms/fields';
import { Form, useSchemaForm } from '../../../shared/forms/form';
import { requiredText } from '../../../shared/forms/schemas';
import { ta } from '../../../shared/i18n/account';
import { Button } from '../../../shared/ui/button';
import { DescriptionList } from '../../../shared/ui/description-list';
import { ConfirmDialog, Dialog } from '../../../shared/ui/dialog';
import { InlineAlert } from '../../../shared/ui/status';
import { StatusBadge } from '../../../shared/ui/status-badge';
import { showToast } from '../../../shared/ui/toast';
import { canUsePasskeys, createPasskey } from '../passkey';
import { passkeyAlert } from '../passkey-problem';
import { Problem, showFieldProblems, useAttempt } from '../problem';
import { useAccount } from '../use-account';
import { useIdentityCheck } from './identity-check';
import { Moment } from './moment';
import { passkeysQuery, securityKey, type Passkey } from './queries';
import { Subpage } from './subpage';
import { Waiting } from './waiting';

/** The API's own limits. */
const LONGEST_NAME = 60;
const MOST = 10;

function nameRule() {
  return v.object({ name: requiredText(ta('account.passkeys.nameNeeded'), LONGEST_NAME) });
}

function isCeremony(body: { ceremony?: unknown; options?: unknown }): boolean {
  return typeof body.ceremony === 'string' && typeof body.options === 'object';
}

/** Passkeys sign in on their own, unlocked by the device's PIN, fingerprint or face. */
export function PasskeysPage(): ReactNode {
  const { id } = useAccount();
  const client = useQueryClient();
  const passkeys = useQuery(passkeysQuery(id));
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const heading = useRef<HTMLHeadingElement>(null);
  const [renamed, setRenamed] = useState<Passkey>();
  const [removed, setRemoved] = useState<Passkey>();
  const [busy, setBusy] = useState<string>();
  const refresh = () => client.invalidateQueries({ queryKey: securityKey(id) });

  const remove = async (passkey: Passkey) => {
    setBusy(passkey.id);
    await attempt(async () => {
      try {
        await confirmed(() => apiSend('delete', ['/api/v1/account/passkeys/{id}', passkey.id]));
      } catch (reason) {
        // Gone already, which is what was asked for.
        if (!(reason instanceof ApiError && reason.status === 404)) throw reason;
      }
      await refresh();
      showToast(ta('account.passkeys.removed', { name: passkey.name }), 'success');
      heading.current?.focus();
    });
    setBusy(undefined);
  };

  const items = passkeys.data?.items;
  return (
    <Subpage title={ta('account.passkeys.title')} lead={ta('account.passkeys.lead')}>
      {!canUsePasskeys() && (
        <InlineAlert tone="info" title={ta('account.passkeys.unsupported')}>
          {ta('account.passkeys.unsupportedHint')}
        </InlineAlert>
      )}
      <section className="stack" aria-labelledby="passkeys-title">
        <h2 id="passkeys-title" ref={heading} tabIndex={-1}>
          {ta('account.passkeys.yours')}
        </h2>
        {error !== undefined && (passkeyAlert(error) ?? <Problem error={error} />)}
        {items ? (
          items.length === 0 ? (
            <p>{ta('account.passkeys.none')}</p>
          ) : (
            <ul className="register-cards">
              {items.map((passkey) => (
                <PasskeyCard
                  key={passkey.id}
                  passkey={passkey}
                  busy={busy === passkey.id}
                  onRename={setRenamed}
                  onRemove={setRemoved}
                />
              ))}
            </ul>
          )
        ) : (
          <Waiting
            error={passkeys.error}
            onRetry={() => {
              void passkeys.refetch();
            }}
          />
        )}
      </section>
      {items && canUsePasskeys() && (
        <section className="stack" aria-labelledby="new-passkey-title">
          <h2 id="new-passkey-title">{ta('account.passkeys.add')}</h2>
          {items.length >= MOST ? (
            <p>{ta('account.passkeys.full', { most: MOST })}</p>
          ) : (
            <AddForm
              confirmed={confirmed}
              onAdded={async (name) => {
                await refresh();
                showToast(ta('account.passkeys.added', { name }), 'success');
              }}
            />
          )}
        </section>
      )}
      <ConfirmDialog
        title={ta('account.passkeys.removeTitle', { name: removed?.name ?? '' })}
        confirmLabel={ta('account.passkeys.remove')}
        isOpen={removed !== undefined}
        onOpenChange={() => {
          setRemoved(undefined);
        }}
        onConfirm={() => {
          if (removed) void remove(removed);
        }}
      >
        {ta('account.passkeys.removeText')}
      </ConfirmDialog>
      <Dialog
        title={ta('account.passkeys.renameTitle')}
        isOpen={renamed !== undefined}
        onOpenChange={() => {
          setRenamed(undefined);
        }}
      >
        {renamed && (
          <RenameForm
            passkey={renamed}
            onSaved={async () => {
              await refresh();
              setRenamed(undefined);
              showToast(ta('account.devices.renamed'), 'success');
            }}
          />
        )}
      </Dialog>
      {dialog}
    </Subpage>
  );
}

function PasskeyCard({
  passkey,
  busy,
  onRename,
  onRemove,
}: {
  passkey: Passkey;
  busy: boolean;
  onRename: (passkey: Passkey) => void;
  onRemove: (passkey: Passkey) => void;
}): ReactNode {
  const { name } = passkey;
  return (
    <li className="register-card">
      <div className="cluster">
        <h3>{name}</h3>
        {passkey.synced && (
          <StatusBadge tone="neutral">{ta('account.passkeys.synced')}</StatusBadge>
        )}
      </div>
      <DescriptionList
        items={[
          { label: ta('account.passkeys.addedAt'), value: <Moment at={passkey.createdAt} /> },
          {
            label: ta('account.passkeys.lastUsed'),
            value: passkey.lastUsedAt ? (
              <Moment at={passkey.lastUsedAt} />
            ) : (
              ta('account.passkeys.notUsedYet')
            ),
          },
        ]}
      />
      <div className="cluster">
        <Button
          variant="secondary"
          aria-label={ta('account.devices.renameNamed', { name })}
          onClick={() => {
            onRename(passkey);
          }}
        >
          {ta('account.devices.rename')}
        </Button>
        <Button
          variant="secondary"
          aria-label={ta('account.devices.removeNamed', { name })}
          isPending={busy}
          onClick={() => {
            onRemove(passkey);
          }}
        >
          {ta('account.passkeys.remove')}
        </Button>
      </div>
    </li>
  );
}

function AddForm({
  confirmed,
  onAdded,
}: {
  confirmed: <T>(request: () => Promise<T>) => Promise<T>;
  onAdded: (name: string) => Promise<void>;
}): ReactNode {
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(nameRule(), { name: '' });
  return (
    <Form
      form={form}
      onValid={({ name }) =>
        attempt(async () => {
          const { ceremony, options } = await confirmed(() =>
            apiAsk('post', '/api/v1/account/passkeys', isCeremony),
          );
          const credential = await createPasskey(options);
          try {
            await apiAsk(
              'post',
              '/api/v1/account/passkeys/confirm',
              (body) => typeof body.id === 'string',
              { ceremony, credential, name },
            );
          } catch (reason) {
            if (showFieldProblems(form, reason)) return;
            throw reason;
          }
          form.reset();
          await onAdded(name);
        })
      }
    >
      <p>{ta('account.passkeys.addHint')}</p>
      <TextField
        name="name"
        label={ta('account.devices.name')}
        description={ta('account.passkeys.nameHint')}
        autoComplete="off"
      />
      {error !== undefined && (passkeyAlert(error) ?? <Problem error={error} />)}
      <Button
        type="submit"
        isPending={form.formState.isSubmitting}
        pendingLabel={ta('account.passkeys.adding')}
      >
        {ta('account.passkeys.add')}
      </Button>
    </Form>
  );
}

function RenameForm({
  passkey,
  onSaved,
}: {
  passkey: Passkey;
  onSaved: () => Promise<void>;
}): ReactNode {
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(nameRule(), { name: passkey.name });
  return (
    <Form
      form={form}
      onValid={({ name }) =>
        attempt(async () => {
          await apiSend('put', ['/api/v1/account/passkeys/{id}', passkey.id], { name });
          await onSaved();
        })
      }
    >
      <TextField name="name" label={ta('account.devices.name')} autoComplete="off" />
      {error !== undefined && <Problem error={error} />}
      <Button
        type="submit"
        isPending={form.formState.isSubmitting}
        pendingLabel={ta('account.reset.sending')}
      >
        {ta('account.devices.save')}
      </Button>
    </Form>
  );
}
