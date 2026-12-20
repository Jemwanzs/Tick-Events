import { useQuery, useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useNavigate } from 'react-router';
import * as v from 'valibot';

import { apiAsk } from '../../shared/api/client';
import { CheckboxGroupField, TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { tw } from '../../shared/i18n/workspace';
import { Button } from '../../shared/ui/button';
import { InlineAlert } from '../../shared/ui/status';
import { showToast } from '../../shared/ui/toast';
import { useAttempt } from '../account/problem';
import { emailAddress } from '../account/rules';
import { useIdentityCheck } from '../account/security/identity-check';
import { Waiting } from '../account/security/waiting';
import { showProblems } from './form-problems';
import { roleName } from './names';
import { placeKey, rolesQuery, workspacesQuery, type Role } from './queries';
import { Refusal } from './refusal';
import { useWorkspace } from './use-workspace';
import { WorkspacePage } from './workspace-page';

/** Invites someone by email. A page, not a dialog, so that a stray press loses nothing. */
export function InvitePage(): ReactNode {
  const { place, workspace, may } = useWorkspace();
  const roles = useQuery({ ...rolesQuery(place), enabled: may('tenant.roles.read') });
  const own = useQuery(workspacesQuery(place.person));
  const isOwner = own.data?.items
    .find(({ id }) => id === workspace.id)
    ?.roles.some(({ id }) => id === 'owner');
  const waiting = roles.data ? own : roles;

  /** Ownership is never offered, and only an owner makes an administrator. */
  const mayOffer = ({ id, custom, permissions }: Role) =>
    id !== 'owner' &&
    (id !== 'administrator' || isOwner) &&
    !custom?.archived &&
    permissions.every(may);

  return (
    <WorkspacePage
      title={tw('workspace.invite.title')}
      lead={tw('workspace.invite.lead')}
      crumbs={[
        {
          label: tw('workspace.invitations.title'),
          to: `/workspaces/${workspace.id}/invitations`,
        },
      ]}
    >
      {!may('tenant.members.invite') ? (
        <InlineAlert tone="warning" title={tw('workspace.problems.notAllowed')}>
          {tw('workspace.problems.notAllowedHint')}
        </InlineAlert>
      ) : !may('tenant.roles.read') ? (
        <InlineAlert tone="warning" title={tw('workspace.invite.noRoles')} />
      ) : roles.data && own.data ? (
        <InviteForm
          options={roles.data.items.filter(mayOffer).map(({ id, custom }) => ({
            value: id,
            label: roleName({ id, ...(custom ? { name: custom.name } : {}) }),
          }))}
        />
      ) : (
        <Waiting
          error={waiting.error}
          onRetry={() => {
            void waiting.refetch();
          }}
        />
      )}
    </WorkspacePage>
  );
}

function InviteForm({
  options,
}: {
  options: readonly { value: string; label: string }[];
}): ReactNode {
  const { place, workspace } = useWorkspace();
  const client = useQueryClient();
  const navigate = useNavigate();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(
    v.object({
      email: emailAddress(),
      roles: v.pipe(v.array(v.string()), v.minLength(1, tw('workspace.problems.roles'))),
    }),
    { email: '', roles: [] },
  );
  return (
    <div className="measure">
      <Form
        form={form}
        onValid={(invitation) =>
          attempt(async () => {
            try {
              await confirmed(() =>
                apiAsk(
                  'post',
                  ['/api/v1/workspaces/{workspaceId}/invitations', workspace.id],
                  (body) => typeof body.id === 'string',
                  invitation,
                ),
              );
            } catch (reason) {
              if (showProblems(form, reason)) return;
              throw reason;
            }
            void client.invalidateQueries({ queryKey: [...placeKey(place), 'invitations'] });
            showToast(tw('workspace.invite.done', { email: invitation.email }), 'success');
            await navigate(`/workspaces/${workspace.id}/invitations`);
          })
        }
      >
        <TextField
          name="email"
          label={tw('workspace.invitations.email')}
          type="email"
          autoComplete="off"
        />
        <CheckboxGroupField
          name="roles"
          label={tw('workspace.invite.roles')}
          description={tw('workspace.invite.rolesHint')}
          options={options}
        />
        {error !== undefined && <Refusal error={error} />}
        <Button
          type="submit"
          isPending={form.formState.isSubmitting}
          pendingLabel={tw('workspace.invite.sending')}
        >
          {tw('workspace.invite.submit')}
        </Button>
      </Form>
      {dialog}
    </div>
  );
}
