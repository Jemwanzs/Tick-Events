import { useEffect, useRef, type ReactNode } from 'react';
import { Link, Outlet, ScrollRestoration, useLocation } from 'react-router';

import { messages } from '../shared/messages';
import { Logo } from '../shared/ui/logo';
import { ThemeSelect } from '../shared/ui/theme-select';
import { ToastRegion } from '../shared/ui/toast';

/** Header and footer around every page. */
export function Layout(): ReactNode {
  const { pathname } = useLocation();
  const shown = useRef(pathname);

  // A browser moves focus on a page load. Do the same when the router changes page.
  useEffect(() => {
    if (shown.current === pathname) return;
    shown.current = pathname;
    document.getElementById('main')?.focus({ preventScroll: true });
  }, [pathname]);

  return (
    <div className="shell">
      <a className="skip-link" href="#main">
        {messages.skipToContent}
      </a>
      <header className="site-header">
        <div className="container">
          <Link to="/" className="logo-link">
            <Logo />
          </Link>
          <ThemeSelect />
        </div>
      </header>
      <Outlet />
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
