import { queryOptions } from '@tanstack/react-query';

import { ApiError, apiGet, type ApiBody } from '../../shared/api/client';

export type PublishedVersion = ApiBody<'/api/v1/legal'>['items'][number];
export type PublishedDocument = ApiBody<'/api/v1/legal/{reference}'>;
export type PublishedText = ApiBody<'/api/v1/legal/{reference}/versions/{number}'>;
export type AccountTerms = ApiBody<'/api/v1/account/legal'>;

// A document that is not published answers 404, which asking again does not change.
const retry = (failures: number, error: Error) =>
  failures < 2 && !(error instanceof ApiError && (error.status ?? 500) < 500);

/** The version in force of each published document. */
export const legalInForceQuery = queryOptions({
  queryKey: ['legal'],
  queryFn: ({ signal }) => apiGet('/api/v1/legal', (body) => Array.isArray(body.items), signal),
  retry,
});

export function publishedDocumentQuery(reference: string) {
  return queryOptions({
    queryKey: ['legal', reference],
    queryFn: ({ signal }) =>
      apiGet(
        ['/api/v1/legal/{reference}', reference],
        (body) => Array.isArray(body.earlier) && Array.isArray(body.upcoming),
        signal,
      ),
    retry,
  });
}

export function publishedVersionQuery(reference: string, number: string) {
  return queryOptions({
    queryKey: ['legal', reference, 'versions', number],
    queryFn: ({ signal }) =>
      apiGet(
        ['/api/v1/legal/{reference}/versions/{number}', reference, number],
        (body) => typeof body.body === 'string',
        signal,
      ),
    retry,
  });
}

/** What the signed-in person is asked to accept, and what they accepted. */
export const accountTermsQuery = queryOptions({
  queryKey: ['account', 'legal'],
  queryFn: ({ signal }) =>
    apiGet('/api/v1/account/legal', (body) => Array.isArray(body.pending), signal),
  retry,
});

/**
 * The versions a new account must accept: in force, asking an account to accept them,
 * written for everyone or organizers, and for no single country (the form asks none).
 * The API checks the same and refuses anything else.
 */
export function askedOfNewAccount(items: readonly PublishedVersion[]): PublishedVersion[] {
  return items.filter(
    (item) =>
      item.acceptance === 'account' &&
      (item.audience === 'everyone' || item.audience === 'organizers') &&
      !item.country,
  );
}

export function legalDocumentPath(reference: string): string {
  return `/legal/${encodeURIComponent(reference)}`;
}

export function legalVersionPath(reference: string, number: number): string {
  return `${legalDocumentPath(reference)}/versions/${String(number)}`;
}

/** True when the API refused the versions sent because they are no longer in force. */
export function isOutOfDate(error: unknown, field: string): boolean {
  return (
    error instanceof ApiError &&
    error.fields.some((problem) => problem.field === field && problem.code === 'OUT_OF_DATE')
  );
}

/** True when the API refused because a version asked for was not sent. */
export function isMissing(error: unknown, field: string): boolean {
  return (
    error instanceof ApiError &&
    error.fields.some((problem) => problem.field === field && problem.code === 'REQUIRED')
  );
}
