import type { ReactNode } from 'react';

import { td } from '../../shared/i18n/developer';
import { NotFoundPage } from '../../shared/not-found-page';
import { Page } from '../../shared/page';
import { ServiceUnavailable } from '../../shared/ui/feedback';
import { summary, useConnection } from './use-connection';

/** Developer check. The API does not offer it in production, so neither do we. */
export function SystemStatusPage(): ReactNode {
  const connection = useConnection();
  if (connection.notOffered) return <NotFoundPage />;

  const result = summary(connection);
  const { values } = connection;
  return (
    <Page title={td('systemStatus.title')}>
      {/* Always present, so that screen readers announce each change. */}
      <p role="status">{td(`systemStatus.${result}`)}</p>
      {values && (
        <dl className="card facts measure">
          <div>
            <dt>{td('systemStatus.product')}</dt>
            <dd>{values.product}</dd>
          </div>
          <div>
            <dt>{td('systemStatus.environment')}</dt>
            <dd>{values.environment}</dd>
          </div>
          <div>
            <dt>{td('systemStatus.schemaVersion')}</dt>
            <dd>{values.schemaVersion}</dd>
          </div>
          <div>
            <dt>{td('systemStatus.databaseTime')}</dt>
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
