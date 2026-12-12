import type { CSSProperties, ReactNode } from 'react';

import symbol from '../../../../../assets/brand/provisional/tickevents-symbol.svg';
import { messages } from '../messages';

/**
 * PROVISIONAL: the supplied concept drawn for development, with the wordmark set
 * in Outfit. Replace it here when approved artwork arrives (GAP-001, TD-001).
 */
export function Logo(): ReactNode {
  return (
    <span className="logo" role="img" aria-label={messages.product}>
      <span
        className="logo-symbol"
        style={{ '--logo-image': `url("${symbol}")` } as CSSProperties}
      />
      <span aria-hidden="true">
        tick<span className="logo-apostrophe">’</span>events
      </span>
    </span>
  );
}
