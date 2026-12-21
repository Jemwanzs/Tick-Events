import { useQuery, useQueryClient } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useNavigate, useParams } from 'react-router';
import * as v from 'valibot';

import { apiAsk, apiSend } from '../../shared/api/client';
import { CheckboxGroupField, TextField } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { optionalText, requiredText } from '../../shared/forms/schemas';
import { tw } from '../../shared/i18n/workspace';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { InlineAlert } from '../../shared/ui/status';
import { StatusBadge } from '../../shared/ui/status-badge';
import { showToast } from '../../shared/ui/toast';
import { useAttempt } from '../account/problem';
import { useIdentityCheck } from '../account/security/identity-check';
import { showProblems } from './form-problems';
import { nameOfRole, permissionGroups } from './permissions';
import { placeKey, rolesQuery, type Role } from './queries';
import { Refusal, Unread } from './refusal';
import { useQuestion } from './use-question';
import { useWorkspace } from './use-workspace';
import { WorkspacePage } from './workspace-page';

/** The API's own limits. */
const LIMITS = { name: 60, description: 300 };

/** One role: what it allows and, for the workspace's own, changing or archiving it. */
export function RolePage(): ReactNode {
  const { roleId = '' } = useParams();
  const { place, workspace, may } = useWorkspace();
  const { data, error, refetch } = useQuery(rolesQuery(place));
  const role = data?.items.find(({ id }) => id === roleId);
  const crumbs = [{ label: tw('workspace.roles.title'), to: `/workspaces/${workspace.id}/roles` }];

  if (!data || !role) {
    return (
      <WorkspacePage title={tw('workspace.roles.title')} crumbs={crumbs}>
        {data ? (
          <InlineAlert tone="warning" title={tw('workspace.problems.changed')}>
            {tw('workspace.rolePage.gone')}
          </InlineAlert>
        ) : (
          <Unread
            error={error}
            onRetry={() => {
              void refetch();
            }}
          />
        )}
      </WorkspacePage>
    );
  }

  const { custom } = role;
  const mayChange =
    custom !== undefined &&
    custom !== null &&
    may('tenant.roles.update') &&
    workspace.status !== 'archived';
  return (
    <WorkspacePage
      title={nameOfRole(role)}
      {...(custom
        ? custom.description && { lead: custom.description }
        : { lead: tw('workspace.rolePage.defaultLead') })}
      crumbs={crumbs}
    >
      <DescriptionList
        items={[
          {
            label: tw('workspace.roles.state'),
            value: (
              <StatusBadge tone={!custom ? 'neutral' : custom.archived ? 'warning' : 'success'}>
                {tw(
                  !custom
                    ? 'workspace.roles.default'
                    : custom.archived
                      ? 'workspace.roles.archived'
                      : 'workspace.roles.own',
                )}
              </StatusBadge>
            ),
          },
          {
            label: tw('workspace.roles.members'),
            value: tw('workspace.roles.memberCount', { count: role.memberCount }),
          },
        ]}
      />
      {custom?.archived && <p className="measure">{tw('workspace.rolePage.archivedLead')}</p>}
      {mayChange && role.permissions.every(may) ? (
        <Change role={role} all={data.permissions} />
      ) : (
        <>
          <Allows permissions={role.permissions} />
          {mayChange && <p className="measure">{tw('workspace.rolePage.beyondYou')}</p>}
        </>
      )}
    </WorkspacePage>
  );
}

/** What a role allows, by area. */
function Allows({ permissions }: { permissions: readonly string[] }): ReactNode {
  return (
    <section className="stack" aria-labelledby="allows-title">
      <h2 id="allows-title">{tw('workspace.rolePage.allows')}</h2>
      {permissions.length === 0 ? (
        <p>{tw('workspace.rolePage.nothing')}</p>
      ) : (
        permissionGroups(permissions).map((group) => (
          <div key={group.label} className="stack">
            <h3>{group.label}</h3>
            <ul>
              {group.options.map(({ value, label }) => (
                <li key={value}>{label}</li>
              ))}
            </ul>
          </div>
        ))
      )}
    </section>
  );
}

/** Changing one of the workspace's own roles, and archiving or restoring it. */
function Change({ role, all }: { role: Role; all: readonly string[] }): ReactNode {
  const { place, workspace } = useWorkspace();
  const { ask, isBusy, problem, dialogs } = useQuestion(place);
  const custom = role.custom;
  if (!custom) return null;
  const name = custom.name;
  const path = ['/api/v1/workspaces/{workspaceId}/roles/{roleId}', workspace.id, role.id] as const;
  const archive = !custom.archived;
  return (
    <>
      <RoleForm
        all={all}
        values={{ name, description: custom.description, permissions: [...role.permissions] }}
        submitLabel={tw('workspace.rolePage.save')}
        send={async (values) => {
          await apiSend('put', path, {
            ...values,
            archived: custom.archived,
            version: custom.version,
          });
          return undefined;
        }}
        done={(values) => tw('workspace.rolePage.saved', { name: values.name })}
      />
      <section className="stack" aria-labelledby="archive-title">
        <h2 id="archive-title">
          {tw(archive ? 'workspace.rolePage.archive' : 'workspace.rolePage.restore')}
        </h2>
        <p className="measure">
          {tw(archive ? 'workspace.rolePage.archive.lead' : 'workspace.rolePage.restore.lead')}
        </p>
        {problem}
        <div>
          <Button
            variant="secondary"
            isPending={isBusy}
            onClick={() => {
              ask({
                title: tw(
                  archive ? 'workspace.rolePage.archive.title' : 'workspace.rolePage.restore.title',
                  {
                    name,
                  },
                ),
                text: tw(
                  archive ? 'workspace.rolePage.archive.lead' : 'workspace.rolePage.restore.lead',
                ),
                confirmLabel: tw(
                  archive ? 'workspace.rolePage.archive' : 'workspace.rolePage.restore',
                ),
                isDanger: archive,
                request: () =>
                  apiSend('put', path, {
                    name,
                    description: custom.description,
                    permissions: [...role.permissions],
                    archived: archive,
                    version: custom.version,
                  }),
                done: tw(
                  archive ? 'workspace.rolePage.archive.done' : 'workspace.rolePage.restore.done',
                  {
                    name,
                  },
                ),
              });
            }}
          >
            {tw(archive ? 'workspace.rolePage.archive' : 'workspace.rolePage.restore')}
          </Button>
        </div>
      </section>
      {dialogs}
    </>
  );
}

interface RoleValues {
  name: string;
  description: string;
  permissions: string[];
}

/** A new role of the workspace's own. */
export function NewRolePage(): ReactNode {
  const { place, workspace, may } = useWorkspace();
  const navigate = useNavigate();
  const { data, error, refetch } = useQuery(rolesQuery(place));
  const base = `/workspaces/${workspace.id}/roles`;
  return (
    <WorkspacePage
      title={tw('workspace.roles.new')}
      lead={tw('workspace.rolePage.newLead')}
      crumbs={[{ label: tw('workspace.roles.title'), to: base }]}
    >
      {!may('tenant.roles.create') ? (
        <InlineAlert tone="warning" title={tw('workspace.problems.notAllowed')}>
          {tw('workspace.problems.notAllowedHint')}
        </InlineAlert>
      ) : data ? (
        <RoleForm
          all={data.permissions}
          values={{ name: '', description: '', permissions: [] }}
          submitLabel={tw('workspace.rolePage.create')}
          send={async (values) => {
            const { id } = await apiAsk(
              'post',
              ['/api/v1/workspaces/{workspaceId}/roles', workspace.id],
              (body) => typeof body.id === 'string',
              values,
            );
            return id;
          }}
          done={(values) => tw('workspace.rolePage.created', { name: values.name })}
          afterwards={async (id) => {
            await navigate(`${base}/${id}`);
          }}
        />
      ) : (
        <Unread
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      )}
    </WorkspacePage>
  );
}

/**
 * Name, description and permissions of a role. Only permissions this person holds are
 * offered, because the API refuses a role that allows more (D-168).
 */
function RoleForm({
  all,
  values,
  submitLabel,
  send,
  done,
  afterwards,
}: {
  all: readonly string[];
  values: RoleValues;
  submitLabel: string;
  /** Gives the new role's id, when there is one. */
  send: (values: RoleValues) => Promise<string | undefined>;
  done: (values: RoleValues) => string;
  /** Where to go with the new role. Otherwise the form stays, with what was saved. */
  afterwards?: (id: string) => Promise<void>;
}): ReactNode {
  const { place, may } = useWorkspace();
  const client = useQueryClient();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();
  const form = useSchemaForm(
    v.object({
      name: requiredText(tw('workspace.problems.name'), LIMITS.name),
      description: optionalText(LIMITS.description),
      permissions: v.array(v.string()),
    }),
    values,
  );
  return (
    <div className="measure">
      <Form
        form={form}
        onValid={(role) =>
          attempt(async () => {
            let id: string | undefined;
            try {
              id = await confirmed(() => send(role));
            } catch (reason) {
              if (showProblems(form, reason, LIMITS)) return;
              // What this page shows may be out of date, and that may be why.
              void client.invalidateQueries({ queryKey: placeKey(place) });
              throw reason;
            }
            await client.invalidateQueries({ queryKey: placeKey(place) });
            showToast(done(role), 'success');
            if (id !== undefined && afterwards) await afterwards(id);
            else form.reset(role);
          })
        }
      >
        <TextField name="name" label={tw('workspace.roles.name')} autoComplete="off" />
        <TextField
          name="description"
          label={tw('workspace.rolePage.description')}
          autoComplete="off"
          isOptional
        />
        <CheckboxGroupField
          name="permissions"
          label={tw('workspace.roles.permissions')}
          description={tw('workspace.rolePage.permissionsHint')}
          groups={permissionGroups(all.filter(may))}
        />
        {error !== undefined && <Refusal error={error} />}
        <Button type="submit" isPending={form.formState.isSubmitting}>
          {submitLabel}
        </Button>
      </Form>
      {dialog}
    </div>
  );
}
