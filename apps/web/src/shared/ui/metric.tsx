import type { ReactNode } from 'react';

import { Figure } from './figure';
import { ArrowDown, ArrowRight, ArrowUp, type Icon } from './icons';

const directionIcons: Record<'up' | 'down' | 'flat', Icon> = {
  up: ArrowUp,
  down: ArrowDown,
  flat: ArrowRight,
};

export interface Trend {
  direction: 'up' | 'down' | 'flat';
  /**
   * The change and what it is compared with, in words: "Up 12% on last week".
   * The arrow only repeats it.
   */
  text: string;
  /** Whether the change is welcome. More refunds is up, and bad. */
  tone?: 'good' | 'bad' | 'neutral';
}

/** Headline figures in rows that wrap. */
export function MetricGrid({ label, children }: { label: string; children: ReactNode }): ReactNode {
  return (
    <ul className="metric-grid" aria-label={label}>
      {children}
    </ul>
  );
}

/**
 * One headline figure (P003 §21), inside a MetricGrid. The caller formats the
 * value, with its currency. With no data, say so in the value; never show a zero
 * that was not counted.
 */
export function MetricCard({
  title,
  value,
  detail,
  trend,
  explanation,
  children,
}: {
  title: string;
  value: string;
  /** A supporting figure, such as "of 500 tickets". */
  detail?: string;
  trend?: Trend;
  /** What the figure counts, when the title leaves doubt. */
  explanation?: string;
  /** An optional small visual, such as a progress bar. */
  children?: ReactNode;
}): ReactNode {
  const TrendIcon = trend && directionIcons[trend.direction];
  return (
    <li className="metric">
      <h3 className="metric-title">{title}</h3>
      <p className="metric-value">
        <Figure value={value} />
      </p>
      {detail && <p className="metric-detail">{detail}</p>}
      {trend && TrendIcon && (
        <p className="metric-trend" data-tone={trend.tone ?? 'neutral'}>
          <TrendIcon className="metric-trend-icon" />
          {trend.text}
        </p>
      )}
      {children}
      {explanation && <p className="metric-detail">{explanation}</p>}
    </li>
  );
}
