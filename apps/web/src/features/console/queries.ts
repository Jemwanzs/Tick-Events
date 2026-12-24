import { infiniteQueryOptions, queryOptions } from '@tanstack/react-query';

import { ApiError, apiGet, type ApiBody } from '../../shared/api/client';

export type StaffAccess = ApiBody<'/api/v1/staff/access'>;
export type PlatformRecord = ApiBody<'/api/v1/staff/audit'>['items'][number];

/** What is kept about the console carries the person's id, so nobody else is shown it. */
export function consoleKey(person: string) {
  return ['console', person] as const;
}

function isAccess(body: Partial<StaffAccess>): boolean {
  return Array.isArray(body.roles) && Array.isArray(body.permissions);
}

function hasItems(body: { items?: unknown }): boolean {
  return Array.isArray(body.items);
}

/** A refusal does not change by asking again at once. */
function retry(failures: number, error: unknown): boolean {
  return failures < 2 && !(error instanceof ApiError && (error.status ?? 500) < 500);
}

/** The caller's platform roles. Asked again whenever the console comes back into view. */
export function staffAccessQuery(person: string) {
  return queryOptions({
    queryKey: [...consoleKey(person), 'access'],
    queryFn: ({ signal }) => apiGet('/api/v1/staff/access', isAccess, signal),
    retry,
  });
}

export function platformHistoryQuery(person: string) {
  return infiniteQueryOptions({
    queryKey: [...consoleKey(person), 'audit'],
    queryFn: ({ signal, pageParam }) =>
      apiGet('/api/v1/staff/audit', hasItems, signal, { before: pageParam }),
    initialPageParam: undefined as string | undefined,
    getNextPageParam: ({ items, more }) => (more ? items.at(-1)?.id : undefined),
    retry,
  });
}
