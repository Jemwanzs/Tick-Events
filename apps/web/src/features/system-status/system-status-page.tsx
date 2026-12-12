import type { ReactNode } from 'react';

import { messages } from '../../shared/messages';
import { NotFoundPage } from '../../shared/not-found-page';
import { Page } from '../../shared/page';
import { ServiceUnavailable } from '../../shared/ui/feedback';
import { summary, useConnection } from './use-connection';

const text = messages.systemStatus;

/** Developer check. The API does not offer it in production, so neither do we. */
export function SystemStatusPage(): ReactNode {
  const connection = useConnection();
  if (connection.notOffered) return <NotFoundPage />;

  const result = summary(connection);
  const { values } = connection;
  return (
    <Page title={text.title}>
      {/* Always present, so that screen readers announce each change. */}
      <p role="status">{text[result]}</p>
      {values && (
        <dl className="card facts measure">
          <div>
            <dt>{text.product}</dt>
            <dd>{values.product}</dd>
          </div>
          <div>
            <dt>{text.environment}</dt>
            <dd>{values.environment}</dd>
          </div>
          <div>
            <dt>{text.schemaVersion}</dt>
            <dd>{values.schemaVersion}</dd>
          </div>
          <div>
            <dt>{text.databaseTime}</dt>
            <dd>
              <time dateTime={values.databaseTime}>{values.databaseTime}</time>
            </dd>
          </div>
        </dl>
      )}
      {result === 'failed' && (
        <ServiceUnavailable reference={connection.reference} onRetry={connection.retry} />
      )}
    </Page>
  );
}
