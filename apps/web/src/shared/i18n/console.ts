import consoleText from './en.console.json';
import { addMessages, translate } from './index';

/** Text of the platform console. Only its pages load it. */
addMessages(consoleText);

export type ConsoleMessageId = keyof typeof consoleText;

export function tc(
  id: ConsoleMessageId,
  values?: Record<string, string | number | boolean | Date | null | undefined>,
): string {
  return translate(id, values);
}

const texts: Record<string, string> = consoleText;

/** The text with this name, if there is one. A newer API may know more than this page. */
export function knownText(
  id: string,
  values?: Record<string, string | number | boolean | Date | null | undefined>,
): string | undefined {
  return id in texts ? translate(id, values) : undefined;
}
