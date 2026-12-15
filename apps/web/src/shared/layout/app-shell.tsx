import { useId, useState, type ReactNode } from 'react';
import { Link, NavLink } from 'react-router';

import { t } from '../i18n';
import { Drawer } from '../ui/dialog';
import { Ellipsis, Menu, PanelLeftClose, PanelLeftOpen } from '../ui/icons';
import { Logo } from '../ui/logo';
import { ThemeSelect } from '../ui/theme-select';
import { ToastRegion } from '../ui/toast';
import { useWidthClass } from '../ui/use-media';
import { useStoredFlag } from './stored-flag';
import { useFocusMainOnNavigate, type NavGroup, type NavItem } from './nav';

/**
 * The frame for signed-in areas (PHASE_02_PLAN, Navigation).
 *
 * | Width   | Organizer workspace               | Owner console          |
 * |---------|-----------------------------------|------------------------|
 * | Phone   | Bottom bar of up to five, the last "More" | Top bar with a menu |
 * | Tablet  | Icon rail                         | Icon rail              |
 * | Desktop | Sidebar that collapses to the rail | Dark sidebar with the logo |
 *
 * The console is dark and carries the platform's name, so nobody mistakes it
 * for a customer's workspace. The workspace name is always visible, and the
 * workspace carries a restrained "Powered by Tick'Events" line (P003 §12).
 * A collapsed sidebar becomes the icon rail, which keeps every label, and the
 * choice is remembered on this device.
 */
export function AppShell({
  variant,
  title,
  groups,
  primary = [],
  tools,
  children,
}: {
  variant: 'workspace' | 'console';
  /** The workspace name, or the console's name. */
  title: string;
  groups: readonly NavGroup[];
  /** Workspace on phones: up to four destinations for the bottom bar. */
  primary?: readonly NavItem[];
  /** Extra header items, such as search or the profile menu, before the theme. */
  tools?: ReactNode;
  children: ReactNode;
}): ReactNode {
  const width = useWidthClass();
  const [menuOpen, setMenuOpen] = useState(false);
  const [collapsed, setCollapsed] = useStoredFlag('tickevents-sidebar-collapsed');
  const sidebarId = useId();
  useFocusMainOnNavigate();
  const bottomBar = variant === 'workspace' && width === 'narrow';
  const rail = width === 'medium' || (width === 'wide' && collapsed);

  return (
    <div className="app-shell" data-variant={variant} data-width={width}>
      <a className="skip-link" href="#main">
        {t('skipToContent')}
      </a>
      <header className="app-header">
        {width === 'wide' && (
          <button
            type="button"
            className="button icon-button"
            data-variant="quiet"
            aria-label={t('navigation.sidebar')}
            aria-expanded={!collapsed}
            aria-controls={sidebarId}
            onClick={() => {
              setCollapsed(!collapsed);
            }}
          >
            {collapsed ? (
              <PanelLeftOpen className="button-icon" />
            ) : (
              <PanelLeftClose className="button-icon" />
            )}
          </button>
        )}
        {variant === 'console' ? (
          <Link to="/" className="logo-link app-header-logo">
            <Logo />
          </Link>
        ) : null}
        <p className="app-title">{title}</p>
        <div className="app-header-tools">
          {tools}
          <ThemeSelect />
          {variant === 'console' && width === 'narrow' && (
            <button
              type="button"
              className="button icon-button"
              data-variant="quiet"
              aria-label={t('navigation.menu')}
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
        <nav
          id={sidebarId}
          className="app-sidebar"
          data-rail={rail || undefined}
          aria-label={title}
        >
          <NavGroups groups={groups} rail={rail} />
          {variant === 'workspace' && !rail && <PoweredBy />}
        </nav>
      )}

      <main id="main" tabIndex={-1} className="app-main" data-bottom-bar={bottomBar || undefined}>
        {children}
      </main>

      {bottomBar && (
        <nav className="bottom-bar" aria-label={title}>
          <ul>
            {primary.slice(0, 4).map((item) => (
              <li key={item.id}>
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
                <span>{t('navigation.more')}</span>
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
        <div key={group.id} className="nav-group">
          {/* On the rail the group name is for screen readers only. */}
          <p
            className={rail ? 'visually-hidden' : 'nav-group-label'}
            id={`${prefix}-${String(index)}`}
          >
            {group.label}
          </p>
          <ul aria-labelledby={`${prefix}-${String(index)}`}>
            {group.items.map((item) => (
              <li key={item.id}>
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

/** A quiet platform credit for organizer-branded areas. Text only, never the logo. */
export function PoweredBy(): ReactNode {
  return <p className="powered-by">{t('poweredBy', { product: t('product') })}</p>;
}
