import { lazy, Suspense, type ReactNode } from 'react';

import { messages } from '../../shared/messages';
import { Main } from '../../shared/page';

const ConnectionPanel = __DIAGNOSTICS__
  ? lazy(() => import('../system-status/connection-panel'))
  : undefined;

/** A temporary foundation screen. The public home page is designed in Phase 07. */
export function HomePage(): ReactNode {
  const text = messages.home;
  return (
    <Main title={messages.product}>
      <div className="home">
        <div className="stack measure">
          <p className="eyebrow">{messages.slogan}</p>
          <h1>{text.title}</h1>
          <p className="lead">{text.introduction}</p>
          <p className="muted">{text.notice}</p>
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
