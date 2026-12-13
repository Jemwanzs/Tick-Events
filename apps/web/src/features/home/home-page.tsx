import { lazy, Suspense, type ReactNode } from 'react';

import { t } from '../../shared/i18n';
import { Main } from '../../shared/page';

const ConnectionPanel = __DIAGNOSTICS__
  ? lazy(() => import('../system-status/connection-panel'))
  : undefined;

/** A temporary foundation screen. The public home page is designed in Phase 07. */
export function HomePage(): ReactNode {
  return (
    <Main title={t('product')}>
      <div className="home">
        <div className="stack measure">
          <p className="eyebrow">{t('slogan')}</p>
          <h1>{t('home.title')}</h1>
          <p className="lead">{t('home.introduction')}</p>
          <p className="muted">{t('home.notice')}</p>
        </div>
        {ConnectionPanel && (
          <Suspense fallback={null}>
            <ConnectionPanel />
          </Suspense>
        )}
      </div>
    </Main>
  );
}
