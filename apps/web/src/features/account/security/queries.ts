import { infiniteQueryOptions, queryOptions } from '@tanstack/react-query';

import { apiGet, type ApiBody } from '../../../shared/api/client';

export type Device = ApiBody<'/api/v1/account/devices'>['items'][number];
export type Session = ApiBody<'/api/v1/sessions'>['items'][number];
export type Passkey = ApiBody<'/api/v1/account/passkeys'>['items'][number];

/**
 * What is kept about a person's security carries their id, so that nobody who signs in
 * later in the same tab is ever shown it.
 */
export function securityKey(person: string) {
  return ['security', person] as const;
}

function hasItems(body: { items?: unknown }): boolean {
  return Array.isArray(body.items);
}

export function secondStepQuery(person: string) {
  return queryOptions({
    queryKey: [...securityKey(person), 'second-step'],
    queryFn: ({ signal }) =>
      apiGet(
        '/api/v1/account/second-step',
        (body) => typeof body.enabled === 'boolean' && typeof body.recoveryCodesLeft === 'number',
        signal,
      ),
  });
}

export function passkeysQuery(person: string) {
  return queryOptions({
    queryKey: [...securityKey(person), 'passkeys'],
    queryFn: ({ signal }) => apiGet('/api/v1/account/passkeys', hasItems, signal),
  });
}

export function devicesQuery(person: string) {
  return queryOptions({
    queryKey: [...securityKey(person), 'devices'],
    queryFn: ({ signal }) => apiGet('/api/v1/account/devices', hasItems, signal),
  });
}

export function sessionsQuery(person: string) {
  return queryOptions({
    queryKey: [...securityKey(person), 'sessions'],
    queryFn: ({ signal }) => apiGet('/api/v1/sessions', hasItems, signal),
  });
}

export function activityQuery(person: string) {
  return infiniteQueryOptions({
    queryKey: [...securityKey(person), 'activity'],
    queryFn: ({ signal, pageParam }) =>
      apiGet('/api/v1/account/activity', hasItems, signal, { before: pageParam }),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: ({ next }) => next ?? undefined,
  });
}
