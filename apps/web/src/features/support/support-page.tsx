import { useQuery } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';

import { t } from '../../shared/i18n';
import { ta } from '../../shared/i18n/account';
import { PageHeader } from '../../shared/layout/page-header';
import { Main } from '../../shared/page';
import { Pagination } from '../../shared/register/pagination';
import { LifeBuoy, Plus } from '../../shared/ui/icons';
import { ButtonLink, TextLink } from '../../shared/ui/link';
import { EmptyState } from '../../shared/ui/status';
import { StatusBadge } from '../../shared/ui/status-badge';
import { Moment } from '../account/security/moment';
import { Waiting } from '../account/security/waiting';
import { useAccount } from '../account/use-account';
import { OWN_PAGE, ownCasesQuery } from './queries';
import { categoryText, reference, statusText, statusTone } from './words';

/** The person's own support cases, most recently changed first (D-329). */
export function SupportPage(): ReactNode {
  const { id: person } = useAccount();
  const [page, setPage] = useState(1);
  const { data, error, refetch } = useQuery(ownCasesQuery(person, page));
  const title = ta('account.support.title');
  const newCase = (
    <ButtonLink to="/account/support/new" icon={Plus}>
      {ta('account.support.new')}
    </ButtonLink>
  );
  return (
    <Main title={t('page.title', { page: title, product: t('product') })}>
      <div className="stack measure">
        <PageHeader
          title={title}
          description={<p>{ta('account.support.lead')}</p>}
          actions={data && data.total > 0 ? newCase : undefined}
        />
        {!data ? (
          <Waiting
            error={error}
            onRetry={() => {
              void refetch();
            }}
          />
        ) : data.total === 0 ? (
          <EmptyState icon={LifeBuoy} title={ta('account.support.none')} action={newCase}>
            <p>{ta('account.support.noneHint')}</p>
          </EmptyState>
        ) : (
          <>
            <ul className="activity" aria-label={ta('account.support.listLabel')}>
              {data.items.map((one) => (
                <li key={one.id}>
                  <TextLink to={`/account/support/${one.id}`} className="activity-what">
                    {ta('account.support.caseTitle', {
                      reference: reference(one.number),
                      subject: one.subject,
                    })}
                  </TextLink>
                  <span className="cluster">
                    <StatusBadge tone={statusTone(one.status)}>
                      {statusText(one.status)}
                    </StatusBadge>
                    <span className="muted">{categoryText(one.category)}</span>
                  </span>
                  <span className="muted">
                    {ta('account.support.lastChange')} <Moment at={one.updatedAt} />
                  </span>
                </li>
              ))}
            </ul>
            {data.total > OWN_PAGE && (
              <Pagination
                page={page}
                pageSize={OWN_PAGE}
                total={data.total}
                onPageChange={setPage}
              />
            )}
          </>
        )}
      </div>
    </Main>
  );
}
