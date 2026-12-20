import { ta } from '../../../shared/i18n/account';

/** What a browser said about itself, in words. */
export function browserName({
  browser,
  system,
}: {
  browser?: string | null;
  system?: string | null;
}): string {
  if (browser && system) return ta('account.browser.onSystem', { browser, system });
  return browser ?? system ?? ta('account.browser.unknown');
}
