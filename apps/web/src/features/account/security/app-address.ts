import { t } from '../../../shared/i18n';

/** Percent-encodes an apostrophe too, which the standard function leaves as it is. */
function encoded(text: string): string {
  return encodeURIComponent(text).replaceAll("'", '%27');
}

/**
 * What an authenticator app reads from the QR code. The API uses the settings that apps
 * assume (SHA-1, six digits, 30 seconds), so they need not be named.
 */
export function appAddress(email: string, key: string): string {
  const issuer = encoded(t('product'));
  return `otpauth://totp/${issuer}:${encoded(email)}?secret=${key}&issuer=${issuer}`;
}
