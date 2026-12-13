import type { ReactNode } from 'react';
import { Link } from 'react-router';

import { t } from './i18n';
import { Page } from './page';

export function NotFoundPage(): ReactNode {
  return (
    <Page title={t('notFound.title')}>
      <p>{t('notFound.body')}</p>
      <p>
        <Link to="/">{t('goHome')}</Link>
      </p>
    </Page>
  );
}
