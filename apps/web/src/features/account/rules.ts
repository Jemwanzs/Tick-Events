import * as v from 'valibot';

import { ta } from '../../shared/i18n/account';

/** The API's own limits. It checks again, and knows which passwords are too common. */
const MINIMUM = 15;
const MAXIMUM = 128;

/** Counted as the API counts: characters, with every way to type an accent made equal. */
function lengthOf(password: string): number {
  return Array.from(password.normalize('NFKC')).length;
}

/** What is still missing, for the text beside the field. */
export function passwordRule(password: string): string {
  return ta('account.passwordRule', {
    minimum: MINIMUM,
    missing: Math.max(0, MINIMUM - lengthOf(password)),
  });
}

export function tooShort(): string {
  return ta('account.problems.tooShort', { minimum: MINIMUM });
}

export function tooLong(): string {
  return ta('account.problems.tooLong', { maximum: MAXIMUM });
}

export function newPassword() {
  return v.pipe(
    v.string(),
    v.check((password) => lengthOf(password) >= MINIMUM, tooShort()),
    v.check((password) => lengthOf(password) <= MAXIMUM, tooLong()),
  );
}

export function repeated(password: string) {
  return v.pipe(
    v.string(),
    v.check((again) => again === password, ta('account.problems.repeat')),
  );
}

export function existingPassword() {
  return v.pipe(v.string(), v.nonEmpty(ta('account.problems.password')));
}

/** From an authenticator app, or a recovery code. The API knows which it is. */
export function anyCode() {
  return v.pipe(v.string(), v.trim(), v.nonEmpty(ta('account.problems.code')));
}

/** Only what is surely a mistake. The API decides. */
export function emailAddress() {
  return v.pipe(v.string(), v.trim(), v.regex(/^[^\s@]+@[^\s@]+$/, ta('account.problems.email')));
}
