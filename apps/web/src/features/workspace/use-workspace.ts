import { createContext, use } from 'react';

import type { Place, Workspace } from './queries';

export interface Here {
  place: Place;
  workspace: Workspace;
  /** For showing the right controls only. The API checks every request again. */
  may: (permission: string) => boolean;
}

export const WorkspaceContext = createContext<Here | undefined>(undefined);

/** The open workspace, for the pages inside it. */
export function useWorkspace(): Here {
  const here = use(WorkspaceContext);
  if (!here) throw new Error('useWorkspace needs an open workspace around it');
  return here;
}
