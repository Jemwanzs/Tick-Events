import { useEffect, useRef } from 'react';

/**
 * For a page that moves on to another step, with another title. Focus then moves as it
 * does between pages, because the button that was pressed is gone. `startAtField` puts
 * it in the step's first field instead.
 */
export function useStepFocus(title: string, startAtField = false): void {
  const shown = useRef(title);
  useEffect(() => {
    if (shown.current === title) return;
    shown.current = title;
    const main = document.getElementById('main');
    const target = startAtField ? main?.querySelector('input') : main;
    target?.focus();
  }, [title, startAtField]);
}
