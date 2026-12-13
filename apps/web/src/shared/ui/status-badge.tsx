import type { ReactNode } from 'react';

import { CircleCheck, CircleMinus, CircleX, Clock, TriangleAlert, type Icon } from './icons';

export type StatusTone = 'neutral' | 'info' | 'success' | 'warning' | 'error';

const toneIcons: Record<StatusTone, Icon> = {
  neutral: CircleMinus,
  info: Clock,
  success: CircleCheck,
  warning: TriangleAlert,
  error: CircleX,
};

/**
 * A record's state: text plus an icon whose shape differs by tone, never colour
 * alone (DESIGN_SYSTEM). Labels come from the state lists in DATA_DICTIONARY,
 * through the caller; the badge decides nothing about what a state means.
 */
export function StatusBadge({ tone, children }: { tone: StatusTone; children: string }): ReactNode {
  const ToneIcon = toneIcons[tone];
  return (
    <span className="status-badge" data-tone={tone}>
      <ToneIcon className="status-badge-icon" />
      {children}
    </span>
  );
}
