import { useState, type ReactNode } from 'react';

import { messages } from '../messages';
import { Button } from '../ui/button';
import { Drawer } from '../ui/dialog';
import { SlidersHorizontal } from '../ui/icons';
import { useWidthClass } from '../ui/use-media';

const text = messages.register;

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
  const label = activeCount > 0 ? text.filtersActive(activeCount) : text.filters;

  if (width !== 'narrow') {
    return (
      <div className="filter-bar" role="group" aria-label={text.filters}>
        {children}
        {activeCount > 0 && (
          <Button variant="quiet" onClick={onClear}>
            {text.clearFilters}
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
      <Drawer title={text.filters} isOpen={isOpen} onOpenChange={setOpen}>
        {(close) => (
          <div className="grid gap-4">
            {children}
            <div className="flex flex-wrap gap-3">
              <Button onClick={close}>{text.showResults}</Button>
              {activeCount > 0 && (
                <Button variant="quiet" onClick={onClear}>
                  {text.clearFilters}
                </Button>
              )}
            </div>
          </div>
        )}
      </Drawer>
    </>
  );
}
