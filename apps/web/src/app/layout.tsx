import type { ReactNode } from 'react';
import { Outlet, ScrollRestoration } from 'react-router';

import { messages } from '../shared/messages';
import { useFocusMainOnNavigate, type NavItem } from '../shared/layout/nav';
import { PublicHeader } from '../shared/layout/public-header';
import { ToastRegion } from '../shared/ui/toast';

// Public pages get links here as they are built. None exist yet, so the header
// has no menu: a link to an unbuilt page would be a dead control.
const publicLinks: readonly NavItem[] = [];

/** Header and footer around every public page. */
export function Layout({
  links = publicLinks,
  children,
}: {
  links?: readonly NavItem[];
  /** In place of the matched route, for previews. */
  children?: ReactNode;
}): ReactNode {
  useFocusMainOnNavigate();
  return (
    <div className="shell">
      <a className="skip-link" href="#main">
        {messages.skipToContent}
      </a>
      <PublicHeader links={links} />
      {children ?? <Outlet />}
      <footer className="site-footer">
        <div className="container">
          <p>{messages.ownership}</p>
        </div>
      </footer>
      <ToastRegion />
      <ScrollRestoration />
    </div>
  );
}
