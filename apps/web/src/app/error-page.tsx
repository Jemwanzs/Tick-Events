import { useEffect, type ReactNode } from 'react';
import { useRouteError } from 'react-router';

import { t } from '../shared/i18n';
import { Page } from '../shared/page';

/** Shown when a page fails to load or draw. Never shows the technical detail. */
export function ErrorPage(): ReactNode {
  const error = useRouteError();
  useEffect(() => {
    console.error(error);
  }, [error]);
  return (
    <Page title={t('crash.title')}>
      <p>{t('crash.body')}</p>
      <p>
        {/* A full page load clears whatever state caused the fault. */}
        <a href="/">{t('goHome')}</a>
      </p>
    </Page>
  );
}
