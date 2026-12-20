import { useInfiniteQuery } from '@tanstack/react-query';
import type { ReactNode } from 'react';

import { t } from '../../../shared/i18n';
import { activityText, ta } from '../../../shared/i18n/account';
import { PageHeader } from '../../../shared/layout/page-header';
import { Main } from '../../../shared/page';
import { Button } from '../../../shared/ui/button';
import { TextLink } from '../../../shared/ui/link';
import { useAccount } from '../account-area';
import { Problem } from '../problem';
import { browserName } from './browser';
import { Moment } from './moment';
import { activityQuery } from './queries';
import { Waiting } from './waiting';

/** What happened to the account lately, newest first. */
export function ActivityPage(): ReactNode {
  const { id } = useAccount();
  const { data, error, refetch, hasNextPage, fetchNextPage, isFetchingNextPage } = useInfiniteQuery(
    activityQuery(id),
  );
  const title = ta('account.activity.title');
  return (
    <Main title={t('page.title', { page: title, product: t('product') })}>
      <div className="stack measure">
        <PageHeader title={title} description={<p>{ta('account.activity.lead')}</p>} />
        <p>
          <TextLink to="/account/security">{ta('account.activity.notYou')}</TextLink>
        </p>
        {data ? (
          <ol className="activity">
            {data.pages
              .flatMap(({ items }) => items)
              .map((event, index) => (
                // The list only grows at its end, and the API gives its entries no id.
                <li key={index}>
                  <span className="activity-what">{activityText(event.action)}</span>
                  <span className="muted">
                    {browserName(event)} · <Moment at={event.occurredAt} />
                  </span>
                </li>
              ))}
          </ol>
        ) : (
          <Waiting
            error={error}
            onRetry={() => {
              void refetch();
            }}
          />
        )}
        {data && error && <Problem error={error} />}
        {hasNextPage && (
          <Button
            variant="secondary"
            isPending={isFetchingNextPage}
            onClick={() => {
              void fetchNextPage();
            }}
          >
            {ta('account.activity.older')}
          </Button>
        )}
      </div>
    </Main>
  );
}
