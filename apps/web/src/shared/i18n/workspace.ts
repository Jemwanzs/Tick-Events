import workspace from './en.workspace.json';
import { addMessages, translate } from './index';

/** Text of the workspace pages. As with the account text, only those pages load it. */
addMessages(workspace);

export type WorkspaceMessageId = keyof typeof workspace;

export function tw(
  id: WorkspaceMessageId,
  values?: Record<string, string | number | boolean | Date | null | undefined>,
): string {
  return translate(id, values);
}

const texts: Record<string, string> = workspace;

/** The text with this name, if there is one. A newer API may know more than this page. */
export function knownText(
  id: string,
  values?: Record<string, string | number | boolean | Date | null | undefined>,
): string | undefined {
  return id in texts ? translate(id, values) : undefined;
}
