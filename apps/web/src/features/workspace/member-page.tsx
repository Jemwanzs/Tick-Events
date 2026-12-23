import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useMemo, type ReactNode } from 'react';
import { useParams } from 'react-router';
import * as v from 'valibot';

import { apiSend } from '../../shared/api/client';
import { localDateTime } from '../../shared/forms/event-time';
import { TimedChoicesField, type Option, type TimedChoice } from '../../shared/forms/fields';
import { Form, useSchemaForm } from '../../shared/forms/form';
import { timedChoices, type Chosen } from '../../shared/forms/schemas';
import { tw } from '../../shared/i18n/workspace';
import { Button } from '../../shared/ui/button';
import { DescriptionList } from '../../shared/ui/description-list';
import { TextLink } from '../../shared/ui/link';
import { showToast } from '../../shared/ui/toast';
import { useAttempt } from '../account/problem';
import { useIdentityCheck } from '../account/security/identity-check';
import { useMoments, useOwnTimeZone } from '../account/security/moment';
import { showProblems } from './form-problems';
import { roleName, State } from './names';
import { OfferOwnership, OwnershipOffer } from './ownership';
import { nameOfRole, permissionName } from './permissions';
import { memberAccessQuery, placeKey, rolesQuery, type MemberAccess, type Role } from './queries';
import { Refusal, Unread } from './refusal';
import { mayActOn, mayGive, useOwnRoles } from './rules';
import { useWorkspace } from './use-workspace';
import { WorkspacePage } from './workspace-page';

interface Grant {
  value: string;
  expiresAt?: string | null | undefined;
}

/** One member: their roles and own permissions, changing them, and handing over ownership. */
export function MemberPage(): ReactNode {
  const { membershipId = '' } = useParams();
  const here = useWorkspace();
  const { place, workspace, may } = here;
  const access = useQuery(memberAccessQuery(place, membershipId));
  const roles = useQuery(rolesQuery(place));
  const own = useOwnRoles();
  const crumbs = [
    { label: tw('workspace.people.title'), to: `/workspaces/${workspace.id}/people` },
  ];

  if (!access.data || !roles.data) {
    const failed = access.data ? roles : access;
    return (
      <WorkspacePage title={tw('workspace.people.title')} crumbs={crumbs}>
        <Unread
          error={failed.error}
          onRetry={() => {
            void failed.refetch();
          }}
        />
      </WorkspacePage>
    );
  }

  const member = access.data;
  const holds = (role: string) => member.roles.some((grant) => grant.role === role);
  const mayChange =
    may('tenant.roles.assign') &&
    own.roles !== undefined &&
    mayActOn(
      { ...member, roles: member.roles.map(({ role }) => ({ id: role })) },
      here,
      own.isOwner,
    );
  const mayHandOver =
    own.isOwner &&
    member.status === 'active' &&
    member.membershipId !== workspace.membershipId &&
    !holds('owner') &&
    workspace.status !== 'archived';

  return (
    <WorkspacePage title={member.name} crumbs={crumbs}>
      <DescriptionList
        items={[
          {
            label: tw('workspace.people.status'),
            value: <State of="member" status={member.status} />,
          },
        ]}
      />
      {may('tenant.audit.read') && (
        <p>
          <TextLink
            to={`/workspaces/${workspace.id}/history?${new URLSearchParams({ member: member.membershipId }).toString()}`}
          >
            {tw('workspace.history.ofMember')}
          </TextLink>
        </p>
      )}
      {mayChange ? (
        <AccessForm member={member} roles={roles.data.items} all={roles.data.permissions} />
      ) : (
        <Holds member={member} roles={roles.data.items} />
      )}
      <OwnershipOffer to={member.membershipId} />
      {mayHandOver && <OfferOwnership to={member.membershipId} name={member.name} />}
    </WorkspacePage>
  );
}

function useRoleLabel(roles: readonly Role[]): (id: string) => string {
  return (id) => {
    const role = roles.find((one) => one.id === id);
    return role ? nameOfRole(role) : roleName({ id });
  };
}

/** A grant in words, with its end if it has one. */
function useGrantText(): (label: string, expiresAt?: string | null) => string {
  const moments = useMoments();
  return (label, expiresAt) =>
    expiresAt ? tw('workspace.access.until', { name: label, until: moments(expiresAt) }) : label;
}

/** What a member holds, for someone who may look and not change it. */
function Holds({ member, roles }: { member: MemberAccess; roles: readonly Role[] }): ReactNode {
  const roleLabel = useRoleLabel(roles);
  const text = useGrantText();
  const list = (items: readonly string[]) =>
    items.length === 0 ? (
      tw('workspace.access.none')
    ) : (
      <ul>
        {items.map((item) => (
          <li key={item}>{item}</li>
        ))}
      </ul>
    );
  return (
    <section className="stack" aria-labelledby="holds-title">
      <h2 id="holds-title">{tw('workspace.access.title')}</h2>
      <DescriptionList
        items={[
          {
            label: tw('workspace.access.roles'),
            value: list(
              member.roles.map(({ role, expiresAt }) => text(roleLabel(role), expiresAt)),
            ),
          },
          {
            label: tw('workspace.access.permissions'),
            value: list(
              member.permissions.map(({ permission, expiresAt }) =>
                text(permissionName(permission), expiresAt),
              ),
            ),
          },
        ]}
      />
    </section>
  );
}

/** The choices this person may change, as the field takes them, and the grants they keep. */
function prepare(
  options: readonly Option[],
  grants: readonly Grant[],
  timeZone: string,
): { values: TimedChoice[]; kept: Grant[] } {
  const values = options.map(({ value }) => {
    const grant = grants.find((one) => one.value === value);
    const end = grant?.expiresAt
      ? localDateTime(grant.expiresAt, timeZone)
      : { date: '', time: '' };
    return { on: grant !== undefined, ...end };
  });
  // Nobody takes what they could not give: these go back unchanged.
  const kept = grants.filter(({ value }) => !options.some((option) => option.value === value));
  return { values, kept };
}

/**
 * What was chosen, keeping an end exactly as it was when its date and time were left
 * alone: the field shows minutes only.
 */
function merge(chosen: readonly Chosen[], before: readonly Grant[], timeZone: string): Grant[] {
  return chosen.map(({ value, until }) => {
    const old = before.find((grant) => grant.value === value);
    const same =
      old?.expiresAt &&
      until !== null &&
      JSON.stringify(localDateTime(old.expiresAt, timeZone)) ===
        JSON.stringify(localDateTime(until, timeZone));
    return { value, expiresAt: same ? old.expiresAt : until };
  });
}

/** Changing a member's roles and own permissions, each for good or until a time. */
function AccessForm({
  member,
  roles,
  all,
}: {
  member: MemberAccess;
  roles: readonly Role[];
  all: readonly string[];
}): ReactNode {
  const { place, workspace, may } = useWorkspace();
  const { isOwner } = useOwnRoles();
  const client = useQueryClient();
  const timeZone = useOwnTimeZone();
  const roleLabel = useRoleLabel(roles);
  const text = useGrantText();
  const { confirmed, dialog } = useIdentityCheck();
  const { error, attempt } = useAttempt();

  const setup = useMemo(() => {
    const roleOptions = roles
      .filter((role) => mayGive(role, may, isOwner))
      .map((role) => ({ value: role.id, label: nameOfRole(role) }));
    const permissionOptions = all
      .filter(may)
      .map((permission) => ({ value: permission, label: permissionName(permission) }));
    const roleGrants = member.roles.map(({ role, expiresAt }) => ({ value: role, expiresAt }));
    const permissionGrants = member.permissions.map(({ permission, expiresAt }) => ({
      value: permission,
      expiresAt,
    }));
    return {
      roleOptions,
      permissionOptions,
      roleGrants,
      permissionGrants,
      roles: prepare(roleOptions, roleGrants, timeZone),
      permissions: prepare(permissionOptions, permissionGrants, timeZone),
    };
  }, [roles, all, may, isOwner, member, timeZone]);

  const form = useSchemaForm(
    v.object({
      roles: timedChoices(setup.roleOptions, timeZone),
      permissions: timedChoices(setup.permissionOptions, timeZone),
    }),
    { roles: setup.roles.values, permissions: setup.permissions.values },
  );
  const kept = [
    ...setup.roles.kept.map(({ value, expiresAt }) => text(roleLabel(value), expiresAt)),
    ...setup.permissions.kept.map(({ value, expiresAt }) => text(permissionName(value), expiresAt)),
  ];

  return (
    <section className="stack" aria-labelledby="access-title">
      <h2 id="access-title">{tw('workspace.access.title')}</h2>
      <p className="measure">{tw('workspace.access.lead')}</p>
      {kept.length > 0 && (
        <div className="measure stack">
          <p>{tw('workspace.access.kept')}</p>
          <ul>
            {kept.map((item) => (
              <li key={item}>{item}</li>
            ))}
          </ul>
        </div>
      )}
      <div className="measure">
        <Form
          form={form}
          onValid={(chosen) =>
            attempt(async () => {
              const body = {
                version: member.version,
                roles: [
                  ...merge(chosen.roles, setup.roleGrants, timeZone),
                  ...setup.roles.kept,
                ].map(({ value, expiresAt }) => ({ role: value, expiresAt: expiresAt ?? null })),
                permissions: [
                  ...merge(chosen.permissions, setup.permissionGrants, timeZone),
                  ...setup.permissions.kept,
                ].map(({ value, expiresAt }) => ({
                  permission: value,
                  expiresAt: expiresAt ?? null,
                })),
              };
              try {
                await confirmed(() =>
                  apiSend(
                    'put',
                    [
                      '/api/v1/workspaces/{workspaceId}/members/{membershipId}/access',
                      workspace.id,
                      member.membershipId,
                    ],
                    body,
                  ),
                );
              } catch (reason) {
                if (showProblems(form, reason)) return;
                void client.invalidateQueries({ queryKey: placeKey(place) });
                throw reason;
              }
              await client.invalidateQueries({ queryKey: placeKey(place) });
              showToast(tw('workspace.access.done', { name: member.name }), 'success');
            })
          }
        >
          <TimedChoicesField
            name="roles"
            label={tw('workspace.access.roles')}
            description={tw('workspace.access.rolesHint')}
            options={setup.roleOptions}
            timeZone={timeZone}
          />
          <TimedChoicesField
            name="permissions"
            label={tw('workspace.access.permissions')}
            description={tw('workspace.access.permissionsHint')}
            options={setup.permissionOptions}
            timeZone={timeZone}
          />
          {error !== undefined && <Refusal error={error} />}
          <Button type="submit" isPending={form.formState.isSubmitting}>
            {tw('workspace.access.save')}
          </Button>
        </Form>
      </div>
      {dialog}
    </section>
  );
}
