import type { ReactNode } from 'react';

import { ta } from '../../../shared/i18n/account';
import { Button } from '../../../shared/ui/button';
import { Copy } from '../../../shared/ui/icons';
import { showToast } from '../../../shared/ui/toast';

/** Copies text that is also on the page, so it can still be selected if this fails. */
export function CopyButton({ text, children }: { text: string; children: string }): ReactNode {
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      showToast(ta('account.copy.done'), 'success');
    } catch {
      showToast(ta('account.copy.failed'), 'error');
    }
  };
  return (
    <Button
      variant="secondary"
      icon={Copy}
      onClick={() => {
        void copy();
      }}
    >
      {children}
    </Button>
  );
}
