import type { ReactNode } from 'react';

import { t } from './i18n';

/** The landmark, main heading and browser title that every page needs. */
export function Page({ title, children }: { title: string; children: ReactNode }): ReactNode {
  return (
    <Main title={t('page.title', { page: title, product: t('product') })}>
      <div className="stack">
        <h1>{title}</h1>
        {children}
      </div>
    </Main>
  );
}

/** For pages that arrange their own heading. */
export function Main({ title, children }: { title: string; children: ReactNode }): ReactNode {
  return (
    <main id="main" tabIndex={-1} className="site-main">
      <title>{title}</title>
      <div className="container">{children}</div>
    </main>
  );
}
