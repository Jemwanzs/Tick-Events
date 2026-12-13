import { useState, type ReactNode } from 'react';

import { t } from '../i18n';
import { Button } from '../ui/button';
import { Drawer } from '../ui/dialog';
import { SlidersHorizontal } from '../ui/icons';
import { useWidthClass } from '../ui/use-media';

/**
 * Filters for a register. Inline from 40rem; on phones, behind a button that
 * shows how many are active and opens a full-height panel (RESPONSIVE_DESIGN).
 * The controls are the caller's, and apply as they change.
 */
export function FilterBar({
  activeCount,
  onClear,
  children,
}: {
  activeCount: number;
  onClear: () => void;
  children: ReactNode;
}): ReactNode {
  const width = useWidthClass();
  const [isOpen, setOpen] = useState(false);
  const label =
    activeCount > 0 ? t('register.filtersActive', { count: activeCount }) : t('register.filters');

  if (width !== 'narrow') {
    return (
      <div className="filter-bar" role="group" aria-label={t('register.filters')}>
        {children}
        {activeCount > 0 && (
          <Button variant="quiet" onClick={onClear}>
            {t('register.clearFilters')}
          </Button>
        )}
      </div>
    );
  }
  return (
    <>
      <Button
        variant="secondary"
        icon={SlidersHorizontal}
        onClick={() => {
          setOpen(true);
        }}
      >
        {label}
      </Button>
      <Drawer title={t('register.filters')} isOpen={isOpen} onOpenChange={setOpen}>
        {(close) => (
          <div className="grid gap-4">
            {children}
            <div className="flex flex-wrap gap-3">
              <Button onClick={close}>{t('register.showResults')}</Button>
              {activeCount > 0 && (
                <Button variant="quiet" onClick={onClear}>
                  {t('register.clearFilters')}
                </Button>
              )}
            </div>
          </div>
        )}
      </Drawer>
    </>
  );
}
