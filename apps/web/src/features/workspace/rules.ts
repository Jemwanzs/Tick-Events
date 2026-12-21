import { useQuery } from '@tanstack/react-query';

import { workspacesQuery, type OwnRole, type Role } from './queries';
import { useWorkspace } from './use-workspace';

/**
 * The roles this person holds here. From the list of their workspaces, which the
 * workspace itself does not repeat.
 */
export function useOwnRoles(): {
  roles: readonly OwnRole[] | undefined;
  isOwner: boolean;
  error: unknown;
  refetch: () => Promise<unknown>;
} {
  const { place, workspace } = useWorkspace();
  const { data, error, refetch } = useQuery(workspacesQuery(place.person));
  const roles = data?.items.find(({ id }) => id === workspace.id)?.roles;
  return { roles, isOwner: roles?.some(({ id }) => id === 'owner') ?? false, error, refetch };
}

interface Someone {
  membershipId: string;
  status: string;
  roles: readonly { id: string }[];
}

/**
 * Whether anything may be done about this member at all (D-168): never about oneself,
 * an owner, someone who left, or in an archived workspace; about an administrator
 * only by an owner. The API decides each request again.
 */
export function mayActOn(
  member: Someone,
  here: { workspace: { membershipId: string; status: string } },
  isOwner: boolean,
): boolean {
  const has = (role: string) => member.roles.some(({ id }) => id === role);
  return !(
    here.workspace.status === 'archived' ||
    member.status === 'ended' ||
    member.membershipId === here.workspace.membershipId ||
    has('owner') ||
    (has('administrator') && !isOwner)
  );
}

/**
 * Roles this person may give: never ownership, which needs both people; an
 * administrator only by an owner; no archived role; none that allows more than they
 * hold themselves.
 */
export function mayGive(
  role: Role,
  may: (permission: string) => boolean,
  isOwner: boolean,
): boolean {
  return (
    role.id !== 'owner' &&
    (role.id !== 'administrator' || isOwner) &&
    !role.custom?.archived &&
    role.permissions.every(may)
  );
}
