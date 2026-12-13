import { useSyncExternalStore } from 'react';

/** The breakpoints in the design tokens, as media queries. */
export const widths = {
  medium: '(min-width: 40rem)',
  wide: '(min-width: 60rem)',
} as const;

/**
 * Whether a media query matches now, kept up to date. Used where the markup
 * itself changes with the width, such as a register's cards and table, so the
 * page holds only one of them.
 */
export function useMedia(query: string): boolean {
  return useSyncExternalStore(
    (onChange) => {
      const list = window.matchMedia(query);
      list.addEventListener('change', onChange);
      return () => {
        list.removeEventListener('change', onChange);
      };
    },
    () => window.matchMedia(query).matches,
  );
}

/** narrow below 40rem, medium to 60rem, wide above. */
export function useWidthClass(): 'narrow' | 'medium' | 'wide' {
  const medium = useMedia(widths.medium);
  const wide = useMedia(widths.wide);
  return wide ? 'wide' : medium ? 'medium' : 'narrow';
}
