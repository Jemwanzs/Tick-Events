import { ta } from '../../shared/i18n/account';
import type { StatusTone } from '../../shared/ui/status-badge';

/** What a case may be about now (D-329). Later phases add theirs. */
export const CATEGORIES = [
  'account_access',
  'verification',
  'commercial',
  'technical',
  'security',
  'general',
] as const;

/** The statuses of P005 §27, as the person who asked reads them. */
const STATUSES = [
  'open',
  'assigned',
  'in_progress',
  'awaiting_customer',
  'awaiting_internal_review',
  'resolved',
  'closed',
  'reopened',
] as const;
type Status = (typeof STATUSES)[number];

const TONES: Record<Status, StatusTone> = {
  open: 'info',
  assigned: 'info',
  in_progress: 'info',
  awaiting_customer: 'warning',
  awaiting_internal_review: 'info',
  resolved: 'success',
  closed: 'neutral',
  reopened: 'info',
};

function isStatus(status: string): status is Status {
  return (STATUSES as readonly string[]).includes(status);
}

/** A status in words. A newer API may know one this page does not; it is shown as it is. */
export function statusText(status: string): string {
  return isStatus(status) ? ta(`account.support.status.${status}`) : status;
}

export function statusTone(status: string): StatusTone {
  return isStatus(status) ? TONES[status] : 'neutral';
}

export function categoryText(category: string): string {
  return (CATEGORIES as readonly string[]).includes(category)
    ? ta(`account.support.category.${category as (typeof CATEGORIES)[number]}`)
    : category;
}

/** How everyone refers to a case, such as S-12. */
export function reference(number: number): string {
  return ta('account.support.reference', { number });
}
