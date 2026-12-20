import { useEffect } from 'react';
import { useLocation } from 'react-router';

import type { Icon } from '../ui/icons';

/**
 * A destination in a menu. Menus list only what a person may use and what is
 * built: no dead links (ORGANIZER_WORKSPACE). Hiding an item is a convenience;
 * the backend decides what a person may do.
 */
export interface NavItem {
  /**
   * Stable identifier that never changes with wording or grouping: the module id
   * from MODULE_REGISTER (M01 to M20) in the workspace, or a console function id.
   */
  id: string;
  to: string;
  label: string;
  icon: Icon;
  /** Match the path exactly, for a section's home page. */
  end?: boolean;
  /**
   * The permission the backend will check before this destination is offered
   * (ROLES_AND_PERMISSIONS). Metadata only: menus may hide what a person cannot
   * use, but the backend still refuses the request. Unset until permissions exist.
   */
  permission?: string;
}

export interface NavGroup {
  /** Stable identifier for the group, independent of its label. */
  id: string;
  label: string;
  items: readonly NavItem[];
}

/** A titled list of plain links, such as the legal links in the footer. */
export interface LinkGroup {
  id: string;
  label: string;
  links: readonly { to: string; label: string }[];
}

/** A step in a breadcrumb trail. The last step is the current page and has no link. */
export interface Crumb {
  label: string;
  to?: string;
}

/** Kept outside the frames, because a link can lead from one frame to another. */
let shownPath: string | undefined;
let hasNavigated = false;

/**
 * A browser moves focus to the new page on a full load. Do the same when the
 * router changes page, so screen readers start at the new content. One frame may also
 * take the place of another at the same address, such as a workspace after the page that
 * said it was opening. Focus that was lost with the old frame then moves to the new one.
 */
export function useFocusMainOnNavigate(): void {
  const { pathname } = useLocation();
  useEffect(() => {
    const isFirst = shownPath === undefined;
    const isNewPath = shownPath !== pathname;
    shownPath = pathname;
    // The browser itself takes care of the first page.
    if (isFirst) return;
    if (isNewPath) hasNavigated = true;
    else if (!hasNavigated || document.activeElement !== document.body) return;
    document.getElementById('main')?.focus({ preventScroll: true });
  }, [pathname]);
}
