import type { ReactNode } from 'react';
import { Link, Outlet, ScrollRestoration } from 'react-router';

import { t } from '../shared/i18n';
import { useFocusMainOnNavigate, type LinkGroup, type NavItem } from '../shared/layout/nav';
import { PublicHeader } from '../shared/layout/public-header';
import { CircleUser, Plus } from '../shared/ui/icons';
import { ToastRegion } from '../shared/ui/toast';

// Public pages get links here as they are built. A normal build has none yet, so its
// header has no menu: a link to a page it does not have would be a dead control.
const publicLinks: readonly NavItem[] = __ACCOUNTS__
  ? [
      { id: 'sign-in', to: '/sign-in', label: t('navigation.signIn'), icon: CircleUser },
      {
        id: 'create-account',
        to: '/create-account',
        label: t('navigation.createAccount'),
        icon: Plus,
      },
    ]
  : [];
// The same for legal, contact and support links in the footer.
const footerLinks: readonly LinkGroup[] = __ACCOUNTS__
  ? [
      {
        id: 'footer-legal',
        label: t('footer.legal'),
        links: [{ to: '/legal', label: t('footer.legalDocuments') }],
      },
    ]
  : [];

/** Header and footer around every public page. */
export function Layout({
  links = publicLinks,
  footer = footerLinks,
  children,
}: {
  links?: readonly NavItem[];
  footer?: readonly LinkGroup[];
  /** In place of the matched route, for previews. */
  children?: ReactNode;
}): ReactNode {
  useFocusMainOnNavigate();
  return (
    <div className="shell">
      <a className="skip-link" href="#main">
        {t('skipToContent')}
      </a>
      <PublicHeader links={links} />
      {children ?? <Outlet />}
      <footer className="site-footer">
        <div className="container">
          {footer.length > 0 && (
            <div className="footer-groups">
              {footer.map((group) => (
                <nav key={group.id} aria-label={group.label}>
                  <p className="footer-title">{group.label}</p>
                  <ul>
                    {group.links.map((link) => (
                      <li key={link.to}>
                        <Link to={link.to}>{link.label}</Link>
                      </li>
                    ))}
                  </ul>
                </nav>
              ))}
            </div>
          )}
          <p>{t('ownership')}</p>
        </div>
      </footer>
      <ToastRegion />
      <ScrollRestoration />
    </div>
  );
}
