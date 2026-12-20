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

const texts: Record<string, string> = account;

/** An entry of the account's history. A newer API may know more kinds than this page. */
export function activityText(action: string): string {
  const id = `account.activity.${action}`;
  return id in texts ? translate(id) : ta('account.activity.other');
}
