import type { ReactNode } from 'react';

import { messages } from '../messages';
import { Button } from '../ui/button';
import { ChevronLeft, ChevronRight } from '../ui/icons';

const text = messages.register;

/**
 * Previous and next, with where you are in words. Page numbers alone would not
 * fit a phone, and registers change while they are read, so "page 3 of 12" is
 * stated rather than linked.
 */
export function Pagination({
  page,
  pageSize,
  total,
  locale,
  onPageChange,
}: {
  /** Counted from 1. */
  page: number;
  pageSize: number;
  total: number;
  locale: string;
  onPageChange: (page: number) => void;
}): ReactNode {
  const pages = Math.max(1, Math.ceil(total / pageSize));
  const first = total === 0 ? 0 : (page - 1) * pageSize + 1;
  const last = Math.min(page * pageSize, total);
  const number = new Intl.NumberFormat(locale);
  return (
    <nav className="pagination" aria-label={text.pagination}>
      <p className="pagination-status" aria-live="polite">
        {text.showing(number.format(first), number.format(last), number.format(total))}
      </p>
      <div className="pagination-controls">
        <Button
          variant="secondary"
          icon={ChevronLeft}
          isDisabled={page <= 1}
          onClick={() => {
            onPageChange(page - 1);
          }}
        >
          {text.previous}
        </Button>
        <span className="numeric">{text.pageOf(number.format(page), number.format(pages))}</span>
        <Button
          variant="secondary"
          isDisabled={page >= pages}
          onClick={() => {
            onPageChange(page + 1);
          }}
        >
          {text.next}
          <ChevronRight className="button-icon" />
        </Button>
      </div>
    </nav>
  );
}
