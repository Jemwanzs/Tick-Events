import developer from './en.developer.json';
import { addMessages, translate } from './index';

/**
 * Text of the developer pages (connection details, gallery, layout previews).
 * Only those pages import this module, so normal builds, which leave the pages
 * out, carry none of it.
 */
addMessages(developer);

export type DeveloperMessageId = keyof typeof developer;

export function td(
  id: DeveloperMessageId,
  values?: Record<string, string | number | boolean | Date | null | undefined>,
): string {
  return translate(id, values);
}
