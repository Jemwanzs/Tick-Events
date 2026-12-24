import { createContext, use } from 'react';

import type { NavGroup } from '../../shared/layout/nav';
import type { StaffAccess } from './queries';

export interface Console {
  person: string;
  access: StaffAccess;
  /** The menu as this person may use it, for pages that point to its areas. */
  groups: readonly NavGroup[];
  /** For showing the right controls only. The API checks every request again. */
  may: (permission: string) => boolean;
}

export const ConsoleContext = createContext<Console | undefined>(undefined);

/** The open console, for the pages inside it. */
export function useConsole(): Console {
  const open = use(ConsoleContext);
  if (!open) throw new Error('useConsole needs an open console around it');
  return open;
}
