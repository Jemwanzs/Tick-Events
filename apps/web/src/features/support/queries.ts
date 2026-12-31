import { keepPreviousData, queryOptions } from '@tanstack/react-query';

import { ApiError, apiGet, type ApiBody } from '../../shared/api/client';

export type OwnCaseBody = ApiBody<'/api/v1/support/cases/{id}'>;
export type OwnCase = OwnCaseBody['case'];
export type OwnMessage = OwnCaseBody['messages'][number];

/** How many cases the API answers at a time. */
export const OWN_PAGE = 50;

/** Everything about the person's support cases, kept apart for each person. */
export function supportKey(person: string) {
  return ['support', person] as const;
}

// A refusal does not change by asking again.
function retry(failures: number, error: unknown): boolean {
  return failures < 2 && !(error instanceof ApiError && (error.status ?? 500) < 500);
}

/** One page of the person's cases, most recently changed first. */
export function ownCasesQuery(person: string, page: number) {
  return queryOptions({
    queryKey: [...supportKey(person), 'cases', page],
    queryFn: ({ signal }) =>
      apiGet(
        '/api/v1/support/cases',
        (body) => Array.isArray(body.items) && typeof body.total === 'number',
        signal,
        { page: String(page) },
      ),
    placeholderData: keepPreviousData,
    retry,
  });
}

/** One of the person's cases with its messages. */
export function ownCaseQuery(person: string, id: string) {
  return queryOptions({
    queryKey: [...supportKey(person), 'cases', id],
    queryFn: ({ signal }) =>
      apiGet(
        ['/api/v1/support/cases/{id}', id],
        (body) => typeof body.case === 'object' && Array.isArray(body.messages),
        signal,
      ),
    retry,
  });
}
