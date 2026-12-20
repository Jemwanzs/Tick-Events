import { queryOptions } from '@tanstack/react-query';

import { ApiError, apiGet, type ApiBody } from '../../shared/api/client';

export type Account = ApiBody<'/api/v1/account'>;

function isAccount(body: Partial<Account>): body is Account {
  return (
    typeof body.id === 'string' &&
    typeof body.email === 'string' &&
    typeof body.details?.firstName === 'string'
  );
}

/** Who is signed in. Checked again whenever the person comes back to the page. */
export const accountQuery = queryOptions({
  queryKey: ['account'],
  queryFn: ({ signal }) => apiGet('/api/v1/account', isAccount, signal),
  // An answer such as "not signed in" does not change by asking again.
  retry: (failures, error) =>
    failures < 2 && !(error instanceof ApiError && (error.status ?? 500) < 500),
});

export function isSignedOut(error: unknown): boolean {
  return error instanceof ApiError && error.code === 'NOT_SIGNED_IN';
}
