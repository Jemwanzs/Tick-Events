import type { ReactNode } from 'react';

import { t } from '../../shared/i18n';
import { knownText, tc } from '../../shared/i18n/console';
import { PageHeader } from '../../shared/layout/page-header';
import { InlineAlert } from '../../shared/ui/status';

/** A page of the console. The tab names the console too, so it is never mistaken for a workspace. */
export function ConsolePage({
  title,
  lead,
  actions,
  children,
}: {
  title: string;
  lead?: string | undefined;
  actions?: ReactNode;
  children: ReactNode;
}): ReactNode {
  return (
    <div className="stack">
      <title>
        {t('page.title', { page: `${title} · ${tc('console.name')}`, product: t('product') })}
      </title>
      <PageHeader
        title={title}
        description={lead && <p className="measure">{lead}</p>}
        actions={actions}
      />
      {children}
    </div>
  );
}

/** A platform role in words. A newer API may know one this page does not. */
export function staffRoleName(role: string): string {
  return knownText(`console.role.${role}`) ?? tc('console.role.other');
}

/** For a page this person's roles do not reach. The API refuses it anyway. */
export function NotAllowed(): ReactNode {
  return (
    <InlineAlert tone="error" title={tc('console.notAllowed')}>
      {tc('console.notAllowedHint')}
    </InlineAlert>
  );
}
