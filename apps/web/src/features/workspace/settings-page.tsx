import { useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useNavigate } from 'react-router';
import * as v from 'valibot';

import { apiSend } from '../../shared/api/client';
import { TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { requiredText } from '../../shared/forms/schemas';
import { tw } from '../../shared/i18n/workspace';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { showToast } from '../../shared/ui/toast';
import { useAttempt } from '../account/problem';
import { useIdentityCheck } from '../account/security/identity-check';
import { LONGEST_NAME, showProblems } from './form-problems';
import { State } from './names';
import { placeKey, workspacesKey } from './queries';
import { Refusal } from './refusal';
import { useOwnRoles } from './rules';
import { useQuestion } from './use-question';
import { useWorkspace } from './use-workspace';
import { WorkspacePage } from './workspace-page';

/** The states a workspace can be closed from. The API and the database have the same list. */
const CLOSABLE = ['draft', 'pending_verification', 'active', 'archived'];

const MOVES = {
  archive: '/api/v1/workspaces/{workspaceId}/archive',
  reopen: '/api/v1/workspaces/{workspaceId}/reopen',
} as const;

/** The workspace's name, and archiving, reopening or closing it. */
export function SettingsPage(): ReactNode {
  const { workspace, may } = useWorkspace();
  const own = useOwnRoles();
  const archived = workspace.status === 'archived';
  return (
    <WorkspacePage title={tw('workspace.settings.title')} lead={tw('workspace.settings.lead')}>
      <DescriptionList
        items={[
          {
            label: tw('workspace.overview.state'),
            value: <State of="status" status={workspace.status} />,
          },
        ]}
      />
      {archived && <p className="measure">{tw('workspace.settings.archivedNote')}</p>}
      {may('tenant.settings.update') && !archived && (
        // Read again after a change elsewhere, the form starts from the new name.
        <Rename key={`${workspace.name}-${String(workspace.version)}`} />
      )}
      {own.roles !== undefined &&
        (own.isOwner ? (
          <OwnersMoves />
        ) : (
          <p className="measure">{tw('workspace.settings.ownersOnly')}</p>
        ))}
    </WorkspacePage>
  );
}

function Rename(): ReactNode {
  const { place, workspace } = useWorkspace();
  const client = useQueryClient();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(
    v.object({ name: requiredText(tw('workspace.problems.name'), LONGEST_NAME) }),
    { name: workspace.name },
  );
  return (
    <div className="measure">
      <Form
        form={form}
        onValid={({ name }) =>
          attempt(async () => {
            try {
              await confirmed(() =>
                apiSend('put', ['/api/v1/workspaces/{workspaceId}', workspace.id], {
                  name,
                  version: workspace.version,
                }),
              );
            } catch (reason) {
              if (showProblems(form, reason)) return;
              void client.invalidateQueries({ queryKey: placeKey(place) });
              throw reason;
            }
            // The header, the tab and the list of workspaces all show the name.
            await client.invalidateQueries({ queryKey: placeKey(place) });
            await client.invalidateQueries({ queryKey: workspacesKey(place.person) });
            showToast(tw('workspace.settings.renamed', { name }), 'success');
          })
        }
      >
        <TextField name="name" label={tw('workspace.create.name')} autoComplete="off" />
        {error !== undefined && <Refusal error={error} />}
        <div>
          <Button type="submit" isPending={form.formState.isSubmitting}>
            {tw('workspace.settings.save')}
          </Button>
        </div>
      </Form>
      {dialog}
    </div>
  );
}

/** Archiving and reopening ask first; closing, which is for good, needs the name typed. */
function OwnersMoves(): ReactNode {
  const { place, workspace } = useWorkspace();
  const client = useQueryClient();
  const { ask, isBusy, problem, dialogs } = useQuestion(place);
  const { name, status } = workspace;
  const move = status === 'active' ? 'archive' : status === 'archived' ? 'reopen' : undefined;
  return (
    <>
      {move && (
        <section className="stack" aria-labelledby="move-title">
          <h2 id="move-title">{tw(`workspace.settings.${move}`)}</h2>
          <p className="measure">{tw(`workspace.settings.${move}.lead`)}</p>
          {problem}
          <div>
            <Button
              variant="secondary"
              isPending={isBusy}
              onClick={() => {
                ask({
                  title: tw(`workspace.settings.${move}.title`, { name }),
                  text: tw(`workspace.settings.${move}.lead`),
                  confirmLabel: tw(`workspace.settings.${move}`),
                  isDanger: move === 'archive',
                  request: () =>
                    apiSend('post', [MOVES[move], workspace.id], {
                      version: workspace.version,
                    }),
                  done: tw(`workspace.settings.${move}.done`, { name }),
                  afterwards: async () => {
                    await client.invalidateQueries({ queryKey: placeKey(place) });
                    await client.invalidateQueries({ queryKey: workspacesKey(place.person) });
                  },
                });
              }}
            >
              {tw(`workspace.settings.${move}`)}
            </Button>
          </div>
          {dialogs}
        </section>
      )}
      {CLOSABLE.includes(status) && <Close />}
    </>
  );
}

function Close(): ReactNode {
  const { place, workspace } = useWorkspace();
  const client = useQueryClient();
  const navigate = useNavigate();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const { name } = workspace;
  const form = useSchemaForm(
    v.object({
      typed: v.pipe(
        v.string(),
        v.trim(),
        v.check(
          (typed) => typed === name.trim(),
          tw('workspace.settings.close.mismatch', { name }),
        ),
      ),
    }),
    { typed: '' },
  );
  return (
    <section className="stack" aria-labelledby="close-title">
      <h2 id="close-title">{tw('workspace.settings.close')}</h2>
      <p className="measure">{tw('workspace.settings.close.lead')}</p>
      <div className="measure">
        <Form
          form={form}
          onValid={() =>
            attempt(async () => {
              await confirmed(() =>
                apiSend('post', ['/api/v1/workspaces/{workspaceId}/close', workspace.id], {
                  version: workspace.version,
                }),
              );
              showToast(tw('workspace.settings.close.done', { name }), 'success');
              await client.invalidateQueries({ queryKey: workspacesKey(place.person) });
              await navigate('/workspaces');
              // Nothing of it stays in this page's memory.
              client.removeQueries({ queryKey: placeKey(place) });
            })
          }
        >
          <TextField
            name="typed"
            label={tw('workspace.settings.close.confirm')}
            autoComplete="off"
          />
          {error !== undefined && <Refusal error={error} />}
          <div>
            <Button type="submit" variant="danger" isPending={form.formState.isSubmitting}>
              {tw('workspace.settings.close')}
            </Button>
          </div>
        </Form>
      </div>
      {dialog}
    </section>
  );
}
