import account from './en.account.json';
import { addMessages, translate } from './index';

/**
 * Text of the account pages. Only those pages import this module, so it loads with
 * them, and a build without them carries none of it.
 */
addMessages(account);

export type AccountMessageId = keyof typeof account;

export function ta(
  id: AccountMessageId,
  values?: Record<string, string | number | boolean | Date | null | undefined>,
): string {
  return translate(id, values);
}
