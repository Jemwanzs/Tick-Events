import type { ReactNode } from 'react';

import { t } from '../../shared/i18n';
import type { Crumb } from '../../shared/layout/nav';
import { PageHeader } from '../../shared/layout/page-header';
import { useWorkspace } from './use-workspace';

/** A page inside a workspace. The tab names both, for people with several open. */
export function WorkspacePage({
  title,
  lead,
  crumbs,
  actions,
  children,
}: {
  title: string;
  lead?: string;
  crumbs?: readonly Crumb[];
  actions?: ReactNode;
  children: ReactNode;
}): ReactNode {
  const { workspace } = useWorkspace();
  return (
    <div className="stack">
      <title>
        {t('page.title', { page: `${title} · ${workspace.name}`, product: t('product') })}
      </title>
      <PageHeader
        title={title}
        {...(crumbs ? { crumbs } : {})}
        description={lead && <p className="measure">{lead}</p>}
        actions={actions}
      />
      {children}
    </div>
  );
}
