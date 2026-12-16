import { useId, type ReactNode } from 'react';

import { t } from '../i18n';
import { CircleAlert, CircleCheck, Info, TriangleAlert, type Icon } from './icons';

export type AlertTone = 'info' | 'success' | 'warning' | 'error';

const alertIcons: Record<AlertTone, Icon> = {
  info: Info,
  success: CircleCheck,
  warning: TriangleAlert,
  error: CircleAlert,
};

/**
 * A message about this page or section, next to what it is about. Each tone has
 * its own icon as well as colour. Set announce when the alert appears after the
 * page has loaded, so screen readers read it: errors interrupt, others wait.
 */
export function InlineAlert({
  tone = 'info',
  title,
  children,
  announce = false,
  action,
}: {
  tone?: AlertTone;
  title: string;
  children?: ReactNode;
  announce?: boolean;
  action?: ReactNode;
}): ReactNode {
  const ToneIcon = alertIcons[tone];
  const role = announce ? (tone === 'error' ? 'alert' : 'status') : undefined;
  return (
    <div className="inline-alert" data-tone={tone} role={role}>
      <ToneIcon className="inline-alert-icon" />
      <div className="inline-alert-text">
        <p className="inline-alert-title">{title}</p>
        {children && <div>{children}</div>}
        {action && <div className="inline-alert-action">{action}</div>}
      </div>
    </div>
  );
}

/**
 * Progress through a known amount of work, such as an import. The value is also
 * written out, so it does not depend on the bar. Without a value it shows work
 * of unknown length.
 */
export function ProgressBar({
  label,
  value,
  max = 100,
  valueText,
}: {
  label: string;
  value?: number;
  max?: number;
  /** Replaces the percentage, for example "3 of 8 files". */
  valueText?: string;
}): ReactNode {
  const labelId = useId();
  const known = value !== undefined;
  const percent = known ? Math.round((Math.min(Math.max(value, 0), max) / max) * 100) : 0;
  const shown = known ? (valueText ?? `${String(percent)}%`) : undefined;
  return (
    <div className="progress">
      <div className="progress-label">
        <span id={labelId}>{label}</span>
        {shown && <span className="numeric">{shown}</span>}
      </div>
      <div
        className="progress-track"
        role="progressbar"
        aria-labelledby={labelId}
        aria-valuemin={known ? 0 : undefined}
        aria-valuemax={known ? max : undefined}
        aria-valuenow={known ? value : undefined}
        aria-valuetext={shown}
        data-indeterminate={known ? undefined : true}
      >
        <div
          className="progress-fill"
          style={known ? { inlineSize: `${String(percent)}%` } : undefined}
        />
      </div>
    </div>
  );
}

/**
 * Grey shapes where content will appear, so the page does not jump. Hidden
 * from screen readers, which hear one "Loading…" instead. Still when motion is
 * reduced.
 */
export function Skeleton({
  lines = 3,
  label = t('loading'),
}: {
  lines?: number;
  label?: string;
}): ReactNode {
  return (
    <div className="skeleton">
      <span className="visually-hidden" role="status">
        {label}
      </span>
      <div aria-hidden="true" className="skeleton-lines">
        {Array.from({ length: lines }, (_, index) => (
          <span key={index} className="skeleton-line" />
        ))}
      </div>
    </div>
  );
}

/**
 * What a list or page shows when there is nothing in it yet: what would be
 * here, and the next step, if there is one.
 */
export function EmptyState({
  icon: StateIcon,
  title,
  children,
  action,
  level = 2,
}: {
  icon?: Icon;
  title: string;
  /** Heading level, to fit the section it sits in. */
  level?: 2 | 3 | 4;
  children?: ReactNode;
  action?: ReactNode;
}): ReactNode {
  const Heading = ({ 2: 'h2', 3: 'h3', 4: 'h4' } as const)[level];
  return (
    <div className="empty-state">
      {StateIcon && <StateIcon className="empty-state-icon" />}
      <Heading className="empty-state-title">{title}</Heading>
      {children && <div className="measure">{children}</div>}
      {action}
    </div>
  );
}
