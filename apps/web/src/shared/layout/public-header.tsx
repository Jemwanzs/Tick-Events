import { useId, useState, type ReactNode } from 'react';
import { Link, NavLink } from 'react-router';

import { messages } from '../messages';
import { Logo } from '../ui/logo';
import { Menu, X } from '../ui/icons';
import { ThemeSelect } from '../ui/theme-select';
import type { NavItem } from './nav';

/**
 * The public site's top bar. Links sit in the bar from 60rem; below that they
 * sit behind a Menu button that opens a list under the bar. With no links, as
 * now, there is no menu at all. No building-block library, so every public page
 * stays light.
 */
export function PublicHeader({ links }: { links: readonly NavItem[] }): ReactNode {
  const [isOpen, setOpen] = useState(false);
  const menuId = useId();

  const list = (className: string) => (
    <ul className={className}>
      {links.map((link) => (
        <li key={link.to}>
          <NavLink
            to={link.to}
            end={link.end ?? false}
            className="public-nav-link"
            // A chosen link closes the menu.
            onClick={() => {
              setOpen(false);
            }}
          >
            {link.label}
          </NavLink>
        </li>
      ))}
    </ul>
  );

  return (
    <header className="site-header">
      <div className="container site-header-bar">
        <Link to="/" className="logo-link">
          <Logo />
        </Link>
        {links.length > 0 && (
          <nav className="public-nav-wide" aria-label={messages.navigation.main}>
            {list('public-nav-links')}
          </nav>
        )}
        <div className="site-header-tools">
          <ThemeSelect />
          {links.length > 0 && (
            <button
              type="button"
              className="button icon-button header-menu-button"
              data-variant="quiet"
              aria-expanded={isOpen}
              aria-controls={menuId}
              aria-label={messages.navigation.menu}
              onClick={() => {
                setOpen(!isOpen);
              }}
              onKeyDown={(event) => {
                if (event.key === 'Escape') setOpen(false);
              }}
            >
              {isOpen ? <X className="button-icon" /> : <Menu className="button-icon" />}
            </button>
          )}
        </div>
      </div>
      {links.length > 0 && (
        <nav
          id={menuId}
          className="public-nav-narrow container"
          aria-label={messages.navigation.main}
          hidden={!isOpen}
          onKeyDown={(event) => {
            if (event.key === 'Escape') {
              setOpen(false);
              document
                .getElementById(menuId)
                ?.previousElementSibling?.querySelector<HTMLButtonElement>('.header-menu-button')
                ?.focus();
            }
          }}
        >
          {list('public-nav-stack')}
        </nav>
      )}
    </header>
  );
}
