import { useInfiniteQuery } from '@tanstack/react-query';
import { useId, type ReactNode } from 'react';

import { tc } from '../../shared/i18n/console';
import { Button } from '../../shared/ui/button';
import { Problem } from '../account/problem';
import { Waiting } from '../account/security/waiting';
import { Entry } from './audit-page';
import type { RecordsQuery } from './queries';

/** What was done to one thing, newest first, 50 at a time. */
export function RecordHistory({
  query,
  title,
  empty,
}: {
  query: RecordsQuery;
  title: string;
  empty: string;
}): ReactNode {
  const headingId = useId();
  const { data, error, refetch, hasNextPage, fetchNextPage, isFetchingNextPage } =
    useInfiniteQuery(query);
  const records = data?.pages.flatMap(({ items }) => items) ?? [];
  return (
    <section className="stack measure" aria-labelledby={headingId}>
      <h2 id={headingId}>{title}</h2>
      {!data ? (
        <Waiting
          error={error}
          onRetry={() => {
            void refetch();
          }}
        />
      ) : records.length === 0 ? (
        <p>{empty}</p>
      ) : (
        <ol className="activity">
          {records.map((record) => (
            <Entry key={record.id} record={record} />
          ))}
        </ol>
      )}
      {data && error !== null && <Problem error={error} />}
      {hasNextPage && (
        <div>
          <Button
            variant="secondary"
            isPending={isFetchingNextPage}
            onClick={() => {
              void fetchNextPage();
            }}
          >
            {tc('console.audit.older')}
          </Button>
        </div>
      )}
    </section>
  );
}
