import { useId, useState, type ReactNode } from 'react';
import { Link, NavLink } from 'react-router';

import { messages } from '../messages';
import { Drawer } from '../ui/dialog';
import { Ellipsis, Menu } from '../ui/icons';
import { Logo } from '../ui/logo';
import { ThemeSelect } from '../ui/theme-select';
import { ToastRegion } from '../ui/toast';
import { useWidthClass } from '../ui/use-media';
import { useFocusMainOnNavigate, type NavGroup, type NavItem } from './nav';

const text = messages.navigation;

/**
 * The frame for signed-in areas (PHASE_02_PLAN, Navigation).
 *
 * | Width   | Organizer workspace               | Owner console          |
 * |---------|-----------------------------------|------------------------|
 * | Phone   | Bottom bar of up to five, the last "More" | Top bar with a menu |
 * | Tablet  | Icon rail                         | Icon rail              |
 * | Desktop | Sidebar                           | Dark sidebar with the logo |
 *
 * The console is dark and carries the platform's name, so nobody mistakes it
 * for a customer's workspace. The workspace name is always visible.
 */
export function AppShell({
  variant,
  title,
  groups,
  primary = [],
  children,
}: {
  variant: 'workspace' | 'console';
  /** The workspace name, or the console's name. */
  title: string;
  groups: readonly NavGroup[];
  /** Workspace on phones: up to four destinations for the bottom bar. */
  primary?: readonly NavItem[];
  children: ReactNode;
}): ReactNode {
  const width = useWidthClass();
  const [menuOpen, setMenuOpen] = useState(false);
  useFocusMainOnNavigate();
  const bottomBar = variant === 'workspace' && width === 'narrow';

  return (
    <div className="app-shell" data-variant={variant} data-width={width}>
      <a className="skip-link" href="#main">
        {messages.skipToContent}
      </a>
      <header className="app-header">
        {variant === 'console' ? (
          <Link to="/" className="logo-link app-header-logo">
            <Logo />
          </Link>
        ) : null}
        <p className="app-title">{title}</p>
        <div className="app-header-tools">
          <ThemeSelect />
          {variant === 'console' && width === 'narrow' && (
            <button
              type="button"
              className="button icon-button"
              data-variant="quiet"
              aria-label={text.menu}
              onClick={() => {
                setMenuOpen(true);
              }}
            >
              <Menu className="button-icon" />
            </button>
          )}
        </div>
      </header>

      {width !== 'narrow' && (
        <nav className="app-sidebar" data-rail={width === 'medium' || undefined} aria-label={title}>
          <NavGroups groups={groups} rail={width === 'medium'} />
        </nav>
      )}

      <main id="main" tabIndex={-1} className="app-main" data-bottom-bar={bottomBar || undefined}>
        {children}
      </main>

      {bottomBar && (
        <nav className="bottom-bar" aria-label={title}>
          <ul>
            {primary.slice(0, 4).map((item) => (
              <li key={item.to}>
                <NavLink to={item.to} end={item.end ?? false} className="bottom-bar-link">
                  <item.icon className="bottom-bar-icon" />
                  <span>{item.label}</span>
                </NavLink>
              </li>
            ))}
            <li>
              <button
                type="button"
                className="bottom-bar-link"
                aria-haspopup="dialog"
                onClick={() => {
                  setMenuOpen(true);
                }}
              >
                <Ellipsis className="bottom-bar-icon" />
                <span>{text.more}</span>
              </button>
            </li>
          </ul>
        </nav>
      )}

      {width === 'narrow' && (
        <Drawer title={title} isOpen={menuOpen} onOpenChange={setMenuOpen}>
          {(close) => (
            <nav aria-label={title}>
              <NavGroups groups={groups} rail={false} onNavigate={close} />
            </nav>
          )}
        </Drawer>
      )}

      <ToastRegion />
    </div>
  );
}

function NavGroups({
  groups,
  rail,
  onNavigate,
}: {
  groups: readonly NavGroup[];
  rail: boolean;
  onNavigate?: () => void;
}): ReactNode {
  const prefix = useId();
  return (
    <div className="nav-groups">
      {groups.map((group, index) => (
        <div key={group.label} className="nav-group">
          {/* On the rail the group name is for screen readers only. */}
          <p
            className={rail ? 'visually-hidden' : 'nav-group-label'}
            id={`${prefix}-${String(index)}`}
          >
            {group.label}
          </p>
          <ul aria-labelledby={`${prefix}-${String(index)}`}>
            {group.items.map((item) => (
              <li key={item.to}>
                <NavLink
                  to={item.to}
                  end={item.end ?? false}
                  className="nav-link"
                  {...(onNavigate ? { onClick: onNavigate } : {})}
                  // The rail shows a short label under the icon; the name stays whole.
                  {...(rail ? { title: item.label } : {})}
                >
                  <item.icon className="nav-link-icon" />
                  <span className="nav-link-label">{item.label}</span>
                </NavLink>
              </li>
            ))}
          </ul>
        </div>
      ))}
    </div>
  );
}
