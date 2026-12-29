/** Asking for a discount, reading the register and ending one (D-324). */
export const DISCOUNTS_REQUEST = 'platform.discounts.request';
/** Approving a discount, with the right to review requests. */
export const DISCOUNTS_APPROVE = 'platform.discounts.approve';

/** Whether the person may read the discount register. */
export function mayReadDiscounts(may: (permission: string) => boolean): boolean {
  return may(DISCOUNTS_REQUEST) || may(DISCOUNTS_APPROVE);
}
