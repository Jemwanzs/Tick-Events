import type { ReactNode } from 'react';

import { t } from '../i18n';
import { Button } from '../ui/button';
import { ChevronLeft, ChevronRight } from '../ui/icons';

/**
 * Previous and next, with where you are in words. Page numbers alone would not
 * fit a phone, and registers change while they are read, so "page 3 of 12" is
 * stated rather than linked.
 */
export function Pagination({
  page,
  pageSize,
  total,
  onPageChange,
}: {
  /** Counted from 1. */
  page: number;
  pageSize: number;
  total: number;
  onPageChange: (page: number) => void;
}): ReactNode {
  const pages = Math.max(1, Math.ceil(total / pageSize));
  const first = total === 0 ? 0 : (page - 1) * pageSize + 1;
  const last = Math.min(page * pageSize, total);
  return (
    <nav className="pagination" aria-label={t('register.pagination')}>
      <p className="pagination-status" aria-live="polite">
        {t('register.showing', { first, last, total })}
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
          {t('register.previous')}
        </Button>
        <span className="numeric">{t('register.pageOf', { page, pages })}</span>
        <Button
          variant="secondary"
          isDisabled={page >= pages}
          onClick={() => {
            onPageChange(page + 1);
          }}
        >
          {t('register.next')}
          <ChevronRight className="button-icon" />
        </Button>
      </div>
    </nav>
  );
}
