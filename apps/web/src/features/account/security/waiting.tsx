import { useQueryClient } from '@tanstack/react-query';
import { useEffect, type ReactNode } from 'react';

import { ApiError } from '../../../shared/api/client';
import { Loading, ServiceUnavailable } from '../../../shared/ui/feedback';
import { accountQuery, isSignedOut } from '../account';

/** In place of something that is not here yet: that it is loading, or why it did not. */
export function Waiting({ error, onRetry }: { error: unknown; onRetry: () => void }): ReactNode {
  const client = useQueryClient();
  const signedOut = isSignedOut(error);
  useEffect(() => {
    // The account area then asks to sign in.
    if (signedOut) void client.invalidateQueries(accountQuery);
  }, [client, signedOut]);

  if (!error || signedOut) return <Loading />;
  return (
    <ServiceUnavailable
      reference={error instanceof ApiError ? error.requestId : undefined}
      onRetry={onRetry}
    />
  );
}
