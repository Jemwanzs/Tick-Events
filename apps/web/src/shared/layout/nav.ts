import { useEffect, useRef } from 'react';
import { useLocation } from 'react-router';

import type { Icon } from '../ui/icons';

/**
 * A destination in a menu. Menus list only what a person may use and what is
 * built: no dead links (ORGANIZER_WORKSPACE). Hiding an item is a convenience;
 * the backend decides what a person may do.
 */
export interface NavItem {
  to: string;
  label: string;
  icon: Icon;
  /** Match the path exactly, for a section's home page. */
  end?: boolean;
}

export interface NavGroup {
  label: string;
  items: readonly NavItem[];
}

/**
 * A browser moves focus to the new page on a full load. Do the same when the
 * router changes page, so screen readers start at the new content.
 */
export function useFocusMainOnNavigate(): void {
  const { pathname } = useLocation();
  const shown = useRef(pathname);
  useEffect(() => {
    if (shown.current === pathname) return;
    shown.current = pathname;
    document.getElementById('main')?.focus({ preventScroll: true });
  }, [pathname]);
}
