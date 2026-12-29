import { useQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';
import { useParams } from 'react-router';

import { ApiError } from '../../shared/api/client';
import { ta } from '../../shared/i18n/account';
import { LegalText } from '../../shared/legal-text';
import { NotFoundPage } from '../../shared/not-found-page';
import { Page } from '../../shared/page';
import { Loading, ServiceUnavailable } from '../../shared/ui/feedback';
import { TextLink } from '../../shared/ui/link';
import { InlineAlert } from '../../shared/ui/status';
import {
  legalDocumentPath,
  legalInForceQuery,
  legalVersionPath,
  publishedDocumentQuery,
  publishedVersionQuery,
} from './legal';
import { legalDate } from './terms';

/** While loading, or when the service cannot be reached; a 404 is a missing page. */
function Waiting({
  title,
  error,
  onRetry,
}: {
  title: string;
  error: Error | null;
  onRetry: () => void;
}): ReactNode {
  if (error instanceof ApiError && error.status === 404) return <NotFoundPage />;
  return (
    <Page title={title}>
      {error ? (
        <ServiceUnavailable
          reference={error instanceof ApiError ? error.requestId : undefined}
          onRetry={onRetry}
        />
      ) : (
        <Loading />
      )}
    </Page>
  );
}

/** The documents in force now. Drafts and unpublished documents never appear. */
export function LegalIndexPage(): ReactNode {
  const { data, error, refetch } = useQuery(legalInForceQuery);
  const title = ta('account.legal.title');
  if (!data) {
    return (
      <Waiting
        title={title}
        error={error}
        onRetry={() => {
          void refetch();
        }}
      />
    );
  }
  return (
    <Page title={title}>
      <p className="lead">{ta('account.legal.lead')}</p>
      {data.items.length === 0 ? (
        <p>{ta('account.legal.none')}</p>
      ) : (
        <ul className="stack">
          {data.items.map((item) => (
            <li key={item.versionId}>
              <TextLink to={legalDocumentPath(item.reference)}>{item.title}</TextLink>
              <p className="muted">
                {ta('account.legal.inForceSince', {
                  number: item.number,
                  date: legalDate(item.effectiveFrom),
                })}
              </p>
            </li>
          ))}
        </ul>
      )}
    </Page>
  );
}

/** One document: the version in force, notice of the next one, and those before. */
export function LegalDocumentPage(): ReactNode {
  const { reference = '' } = useParams();
  const { data, error, refetch } = useQuery(publishedDocumentQuery(reference));
  if (!data) {
    return (
      <Waiting
        title={ta('account.legal.title')}
        error={error}
        onRetry={() => {
          void refetch();
        }}
      />
    );
  }
  const { current, upcoming, earlier } = data;
  const next = upcoming[0];
  const title = current?.title ?? next?.title ?? ta('account.legal.title');
  return (
    <Page title={title}>
      {current && (
        <p className="muted">
          {ta('account.legal.inForceSince', {
            number: current.number,
            date: legalDate(current.effectiveFrom),
          })}
        </p>
      )}
      {next && (
        <InlineAlert
          title={ta('account.legal.upcoming', {
            number: next.number,
            date: legalDate(next.effectiveFrom),
          })}
        >
          <p>{ta('account.legal.whatChanged', { summary: next.changeSummary })}</p>
          <TextLink to={legalVersionPath(next.reference, next.number)}>
            {ta('account.legal.readVersion', { number: next.number })}
          </TextLink>
        </InlineAlert>
      )}
      {current && <LegalText body={current.body} />}
      {earlier.length > 0 && (
        <section className="stack" aria-labelledby="legal-earlier">
          <h2 id="legal-earlier">{ta('account.legal.earlier')}</h2>
          <ul className="stack">
            {earlier.map((version) => (
              <li key={version.versionId}>
                <TextLink to={legalVersionPath(version.reference, version.number)}>
                  {ta('account.legal.earlierItem', {
                    number: version.number,
                    date: legalDate(version.effectiveFrom),
                  })}
                </TextLink>
              </li>
            ))}
          </ul>
        </section>
      )}
    </Page>
  );
}

/** One published version, as someone may have accepted it. */
export function LegalPublishedVersionPage(): ReactNode {
  const { reference = '', number = '' } = useParams();
  const { data, error, refetch } = useQuery(publishedVersionQuery(reference, number));
  if (!data) {
    return (
      <Waiting
        title={ta('account.legal.title')}
        error={error}
        onRetry={() => {
          void refetch();
        }}
      />
    );
  }
  return (
    <Page title={ta('account.legal.versionTitle', { title: data.title, number: data.number })}>
      <p className="muted">
        {ta('account.legal.appliesFrom', { date: legalDate(data.effectiveFrom) })}
      </p>
      <LegalText body={data.body} />
      <p>
        <TextLink to={legalDocumentPath(data.reference)}>{ta('account.legal.toDocument')}</TextLink>
      </p>
    </Page>
  );
}
