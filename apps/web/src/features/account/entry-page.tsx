import { useEffect, useRef, type ReactNode } from 'react';

import { t } from '../../shared/i18n';
import { Main } from '../../shared/page';

/**
 * The frame of a page with one short form. When the page moves on to its next step,
 * which has another title, focus moves as it does between pages: the button that was
 * pressed is gone. `startAtField` puts it in the step's first field instead.
 */
export function EntryPage({
  title,
  lead,
  startAtField = false,
  children,
}: {
  title: string;
  lead?: string;
  startAtField?: boolean;
  children: ReactNode;
}): ReactNode {
  const shown = useRef(title);
  useEffect(() => {
    if (shown.current === title) return;
    shown.current = title;
    const main = document.getElementById('main');
    const target = startAtField ? main?.querySelector('input') : main;
    target?.focus();
  }, [title, startAtField]);

  return (
    <Main title={t('page.title', { page: title, product: t('product') })}>
      <div className="entry">
        <div className="stack">
          <h1>{title}</h1>
          {lead && <p>{lead}</p>}
        </div>
        {children}
      </div>
    </Main>
  );
}
