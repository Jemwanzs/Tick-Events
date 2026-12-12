import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';

import { ApiError, apiGet } from '../../shared/api/client';
import { messages } from '../../shared/messages';
import { NotFoundPage } from '../../shared/not-found-page';
import { Page } from '../../shared/page';

const text = messages.systemStatus;

/** Developer check. The API does not offer it in production, so neither do we. */
export function SystemStatusPage(): ReactNode {
  const status = useQuery({
    queryKey: ['system-status'],
    queryFn: ({ signal }) => apiGet('/api/v1/system/status', signal),
    retry: false,
  });

  const error = status.error instanceof ApiError ? status.error : undefined;
  if (error?.status === 404) return <NotFoundPage />;

  return (
    <Page title={text.title}>
      {/* Always present, so that screen readers announce each change. */}
      <p role="status">
        {status.isFetching ? text.checking : status.isSuccess ? text.connected : text.failed}
      </p>
      {status.isSuccess && (
        <dl>
          <dt>{text.product}</dt>
          <dd>{status.data.product}</dd>
          <dt>{text.environment}</dt>
          <dd>{status.data.environment}</dd>
          <dt>{text.schemaVersion}</dt>
          <dd>{status.data.schemaVersion}</dd>
          <dt>{text.databaseTime}</dt>
          <dd>
            <time dateTime={status.data.databaseTime}>{status.data.databaseTime}</time>
          </dd>
        </dl>
      )}
      {status.isError && error?.requestId && (
        <p>
          {text.reference}: <code>{error.requestId}</code>
        </p>
      )}
      {status.isError && (
        <button type="button" disabled={status.isFetching} onClick={() => void status.refetch()}>
          {text.tryAgain}
        </button>
      )}
    </Page>
  );
}
