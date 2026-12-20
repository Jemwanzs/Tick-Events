import type { ReactNode } from 'react';

import { t } from '../../shared/i18n';
import { Main } from '../../shared/page';
import { useStepFocus } from './use-step-focus';

/** The frame of a page with one short form. See useStepFocus for `startAtField`. */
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
  useStepFocus(title, startAtField);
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
