import type { ReactNode } from 'react';
import { Link, NavLink } from 'react-router';

import { t } from '../i18n';
import { Logo } from '../ui/logo';
import { ThemeSelect } from '../ui/theme-select';
import { ToastRegion } from '../ui/toast';
import { useWidthClass } from '../ui/use-media';
import { useFocusMainOnNavigate, type NavItem } from './nav';

/**
 * The attendee portal frame (P003 §15, ATTENDEE_PORTAL). Built for phones first:
 * at most five destinations, so a phone shows them all in a bottom bar with no
 * extra menu; from 40rem they sit in a tab row under the header. Content keeps
 * one readable column, because passes and forms are read on the move.
 */
export function AttendeeShell({
  links,
  children,
}: {
  /** Five at most: the bottom bar has no room for a More menu. */
  links: readonly NavItem[];
  children: ReactNode;
}): ReactNode {
  const width = useWidthClass();
  useFocusMainOnNavigate();
  const narrow = width === 'narrow';
  const label = t('navigation.attendee');

  const list = (linkClass: string, iconClass?: string) => (
    <ul>
      {links.slice(0, 5).map((link) => (
        <li key={link.id}>
          <NavLink to={link.to} end={link.end ?? false} className={linkClass}>
            {iconClass && <link.icon className={iconClass} />}
            <span>{link.label}</span>
          </NavLink>
        </li>
      ))}
    </ul>
  );

  return (
    <div className="shell attendee-shell">
      <a className="skip-link" href="#main">
        {t('skipToContent')}
      </a>
      <header className="site-header">
        <div className="container site-header-bar">
          <Link to="/" className="logo-link">
            <Logo />
          </Link>
          <div className="site-header-tools">
            <ThemeSelect />
          </div>
        </div>
      </header>
      {!narrow && (
        <nav className="attendee-tabs" aria-label={label}>
          <div className="container attendee-column">{list('attendee-tab')}</div>
        </nav>
      )}
      <main id="main" tabIndex={-1} className="site-main" data-bottom-bar={narrow || undefined}>
        <div className="container attendee-column">{children}</div>
      </main>
      {narrow && (
        <nav className="bottom-bar" aria-label={label}>
          {list('bottom-bar-link', 'bottom-bar-icon')}
        </nav>
      )}
      <ToastRegion />
    </div>
  );
}
