import { infiniteQueryOptions, queryOptions } from '@tanstack/react-query';

import { ApiError, apiGet, type ApiBody } from '../../shared/api/client';

export type Workspace = ApiBody<'/api/v1/workspaces/{workspaceId}'>;
export type WorkspaceSummary = ApiBody<'/api/v1/workspaces'>['items'][number];
export type Member = ApiBody<'/api/v1/workspaces/{workspaceId}/members'>['items'][number];
export type Invitation = ApiBody<'/api/v1/workspaces/{workspaceId}/invitations'>['items'][number];
export type Role = ApiBody<'/api/v1/workspaces/{workspaceId}/roles'>['items'][number];
export type OwnRole = WorkspaceSummary['roles'][number];

/** Who is looking, and at which workspace. */
export interface Place {
  person: string;
  workspace: string;
}

/**
 * What is kept about workspaces carries the person's id, and what is inside one also the
 * workspace's. Nothing of one can therefore be shown in another, or to someone else.
 */
export function workspacesKey(person: string) {
  return ['workspaces', person] as const;
}

export function placeKey({ person, workspace }: Place) {
  return ['workspace', person, workspace] as const;
}

function hasItems(body: { items?: unknown }): boolean {
  return Array.isArray(body.items);
}

/** A refusal does not change by asking again at once. */
function retry(failures: number, error: unknown): boolean {
  return failures < 2 && !(error instanceof ApiError && (error.status ?? 500) < 500);
}

export function workspacesQuery(person: string) {
  return queryOptions({
    queryKey: workspacesKey(person),
    queryFn: ({ signal }) => apiGet('/api/v1/workspaces', hasItems, signal),
    retry,
  });
}

export function workspaceQuery(place: Place) {
  return queryOptions({
    queryKey: [...placeKey(place), 'itself'],
    queryFn: ({ signal }) =>
      apiGet(
        ['/api/v1/workspaces/{workspaceId}', place.workspace],
        (body) => typeof body.name === 'string' && Array.isArray(body.permissions),
        signal,
      ),
    retry,
  });
}

export function rolesQuery(place: Place) {
  return queryOptions({
    queryKey: [...placeKey(place), 'roles'],
    queryFn: ({ signal }) =>
      apiGet(['/api/v1/workspaces/{workspaceId}/roles', place.workspace], hasItems, signal),
    retry,
  });
}

export interface MemberFilter {
  search: string;
  /** Empty for everyone who has not left. */
  status: string;
  role: string;
  sort: string;
}

export function membersQuery(place: Place, filter: MemberFilter) {
  return infiniteQueryOptions({
    queryKey: [...placeKey(place), 'members', filter],
    queryFn: ({ signal, pageParam }) =>
      apiGet(['/api/v1/workspaces/{workspaceId}/members', place.workspace], hasItems, signal, {
        ...filter,
        after: pageParam,
      }),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: ({ items, more }) => (more ? items.at(-1)?.membershipId : undefined),
    retry,
  });
}

export function invitationsQuery(place: Place, status: string) {
  return infiniteQueryOptions({
    queryKey: [...placeKey(place), 'invitations', status],
    queryFn: ({ signal, pageParam }) =>
      apiGet(['/api/v1/workspaces/{workspaceId}/invitations', place.workspace], hasItems, signal, {
        status,
        before: pageParam,
      }),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: ({ items, more }) => (more ? items.at(-1)?.id : undefined),
    retry,
  });
}

export type MemberAccess =
  ApiBody<'/api/v1/workspaces/{workspaceId}/members/{membershipId}/access'>;
export type Offer = NonNullable<ApiBody<'/api/v1/workspaces/{workspaceId}/ownership'>['offer']>;

export function memberAccessQuery(place: Place, membership: string) {
  return queryOptions({
    queryKey: [...placeKey(place), 'access', membership],
    queryFn: ({ signal }) =>
      apiGet(
        [
          '/api/v1/workspaces/{workspaceId}/members/{membershipId}/access',
          place.workspace,
          membership,
        ],
        (body) => Array.isArray(body.roles) && Array.isArray(body.permissions),
        signal,
      ),
    retry,
  });
}

/** The open offer of ownership, if this person has a part in it. */
export function ownershipQuery(place: Place) {
  return queryOptions({
    queryKey: [...placeKey(place), 'ownership'],
    queryFn: ({ signal }) =>
      apiGet(
        ['/api/v1/workspaces/{workspaceId}/ownership', place.workspace],
        (body) => typeof body === 'object',
        signal,
      ),
    retry,
  });
}

export type Security = ApiBody<'/api/v1/workspaces/{workspaceId}/security'>;

/** The security settings, and how many members have two-step sign-in. */
export function securityQuery(place: Place) {
  return queryOptions({
    queryKey: [...placeKey(place), 'security'],
    queryFn: ({ signal }) =>
      apiGet(
        ['/api/v1/workspaces/{workspaceId}/security', place.workspace],
        (body) => typeof body.secondStepRequired === 'boolean',
        signal,
      ),
    retry,
  });
}

export type AuditRecord = ApiBody<'/api/v1/workspaces/{workspaceId}/audit'>['items'][number];

/** What happened in the workspace, newest first. Only about one member, if given. */
export function historyQuery(place: Place, member: string | undefined) {
  return infiniteQueryOptions({
    queryKey: [...placeKey(place), 'history', member ?? ''],
    queryFn: ({ signal, pageParam }) =>
      apiGet(['/api/v1/workspaces/{workspaceId}/audit', place.workspace], hasItems, signal, {
        member,
        before: pageParam,
      }),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: ({ items, more }) => (more ? items.at(-1)?.id : undefined),
    retry,
  });
}
