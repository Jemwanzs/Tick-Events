import type { ReactNode } from 'react';

import { t } from '../../../shared/i18n';
import { ta } from '../../../shared/i18n/account';
import { PageHeader } from '../../../shared/layout/page-header';
import { Main } from '../../../shared/page';
import { useStepFocus } from '../use-step-focus';

/** The frame of a page below "Security" that changes one thing. */
export function Subpage({
  title,
  lead,
  children,
}: {
  title: string;
  lead: string;
  children?: ReactNode;
}): ReactNode {
  useStepFocus(title);
  return (
    <Main title={t('page.title', { page: title, product: t('product') })}>
      <div className="stack measure">
        <PageHeader
          title={title}
          crumbs={[{ label: ta('account.security.title'), to: '/account/security' }]}
          description={<p>{lead}</p>}
        />
        {children}
      </div>
    </Main>
  );
}
