import type { ReactNode } from 'react';
import { Link } from 'react-router';

import { t } from '../i18n';
import { ChevronRight } from '../ui/icons';
import type { Crumb } from './nav';

/**
 * The top of a page in a signed-in area (P003 §12): breadcrumbs, the one main
 * heading, an optional description, and an area for the page's own actions.
 * Actions wrap under the heading on phones, so they are never squeezed.
 */
export function PageHeader({
  title,
  crumbs = [],
  description,
  actions,
}: {
  title: string;
  /** The trail above this page. The page itself is added as the last step. */
  crumbs?: readonly Crumb[];
  description?: ReactNode;
  actions?: ReactNode;
}): ReactNode {
  return (
    <div className="page-header">
      {crumbs.length > 0 && <Breadcrumbs crumbs={[...crumbs, { label: title }]} />}
      <div className="page-header-row">
        <div className="page-header-text">
          <h1>{title}</h1>
          {description}
        </div>
        {actions && <div className="page-header-actions">{actions}</div>}
      </div>
    </div>
  );
}

/** A trail of links. The current page is the last step, marked and not a link. */
export function Breadcrumbs({ crumbs }: { crumbs: readonly Crumb[] }): ReactNode {
  return (
    <nav aria-label={t('navigation.breadcrumbs')} className="breadcrumbs">
      <ol>
        {crumbs.map((crumb, index) => {
          const last = index === crumbs.length - 1;
          return (
            <li key={`${crumb.label}-${String(index)}`}>
              {last || !crumb.to ? (
                <span {...(last ? { 'aria-current': 'page' as const } : {})}>{crumb.label}</span>
              ) : (
                <Link to={crumb.to}>{crumb.label}</Link>
              )}
              {!last && <ChevronRight className="breadcrumb-separator" />}
            </li>
          );
        })}
      </ol>
    </nav>
  );
}
