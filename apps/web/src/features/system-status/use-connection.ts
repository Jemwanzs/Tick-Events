import { useQuery } from '@tanstack/react-query';
import { useState } from 'react';

import { ApiError, apiGet, type ApiBody } from '../../shared/api/client';

type SystemStatus = ApiBody<'/api/v1/system/status'>;
export type CheckState = 'checking' | 'ok' | 'failed' | 'unknown';

const CHECK_EVERY_MS = 10_000;

function isSystemStatus(body: Partial<SystemStatus>): body is SystemStatus {
  return (
    typeof body.product === 'string' &&
    typeof body.environment === 'string' &&
    typeof body.schemaVersion === 'number' &&
    typeof body.databaseTime === 'string'
  );
}

export interface Connection {
  backend: CheckState;
  database: CheckState;
  /** Values read from the database. Present only while the connection works. */
  values: SystemStatus | undefined;
  /** This API does not offer the check, as in production. */
  notOffered: boolean;
  reference: string | undefined;
  retry: () => void;
}

/** The real state of browser → API → database, checked now and every few seconds. */
export function useConnection(): Connection {
  const [retrying, setRetrying] = useState(false);
  const query = useQuery({
    queryKey: ['system-status'],
    queryFn: ({ signal }) => apiGet('/api/v1/system/status', isSystemStatus, signal),
    retry: false,
    refetchInterval: CHECK_EVERY_MS,
    // The API may be on this computer, so being offline does not rule it out.
    networkMode: 'always',
  });

  const error = query.error instanceof ApiError ? query.error : undefined;
  let backend: CheckState = 'ok';
  let database: CheckState = 'ok';
  if (query.isPending || retrying) {
    backend = database = 'checking';
  } else if (query.isError) {
    // Only the API creates request IDs, so one proves that the API answered.
    backend = error?.requestId ? 'ok' : 'failed';
    database = error?.requestId ? 'failed' : 'unknown';
  }

  return {
    backend,
    database,
    values: database === 'ok' ? query.data : undefined,
    notOffered: error?.status === 404 && error.code === 'NOT_FOUND',
    reference: error?.requestId,
    retry: () => {
      setRetrying(true);
      void query.refetch().finally(() => {
        setRetrying(false);
      });
    },
  };
}

export function summary(connection: Connection): 'checking' | 'connected' | 'failed' {
  if (connection.backend === 'checking') return 'checking';
  return connection.database === 'ok' ? 'connected' : 'failed';
}
