import { useId, type ReactNode } from 'react';

import { t } from '../i18n';
import { ChartColumn } from './icons';
import { EmptyState, Skeleton } from './status';

/**
 * The frame around every chart (DESIGN_SYSTEM, Charts): a title, a sentence that
 * says what the chart shows, the drawing, and the same data as a table. The
 * drawing is hidden from screen readers, which get the sentence and the table.
 */
export function ChartContainer({
  title,
  summary,
  table,
  state = 'ready',
  legend,
  children,
}: {
  title: string;
  /** The main point in words, with units and currency. */
  summary: string;
  table: { columns: readonly string[]; rows: readonly (readonly string[])[] };
  state?: 'ready' | 'loading' | 'empty';
  /** Needed from two series up. One series is named by the title. */
  legend?: ReactNode;
  children?: ReactNode;
}): ReactNode {
  const titleId = useId();
  return (
    <figure className="chart card" aria-labelledby={titleId}>
      <h3 id={titleId}>{title}</h3>
      {state === 'loading' && <Skeleton lines={4} />}
      {state === 'empty' && <EmptyState icon={ChartColumn} title={t('chart.empty')} level={4} />}
      {state === 'ready' && (
        <>
          <p className="chart-summary">{summary}</p>
          {legend}
          <div aria-hidden="true">{children}</div>
          <details className="chart-data">
            <summary>{t('chart.showTable')}</summary>
            <table className="chart-table">
              <caption className="visually-hidden">{title}</caption>
              <thead>
                <tr>
                  {table.columns.map((column) => (
                    <th key={column} scope="col">
                      {column}
                    </th>
                  ))}
                </tr>
              </thead>
              <tbody>
                {table.rows.map(([name = '', ...values]) => (
                  <tr key={name}>
                    <th scope="row">{name}</th>
                    {values.map((value, index) => (
                      <td key={table.columns[index + 1]} className="numeric">
                        {value}
                      </td>
                    ))}
                  </tr>
                ))}
              </tbody>
            </table>
          </details>
        </>
      )}
    </figure>
  );
}

/**
 * Compares a few amounts of the same thing. Bars start at zero and share one
 * colour, because they differ in size, not in kind. Every value is printed, so
 * nothing waits behind a tooltip. Plain HTML; no chart library.
 */
export function BarChart({
  bars,
}: {
  /** text is the value as people read it, with its unit. */
  bars: readonly { label: string; value: number; text: string }[];
}): ReactNode {
  const largest = Math.max(0, ...bars.map((bar) => bar.value));
  return (
    <ul className="bars">
      {bars.map((bar) => (
        <li key={bar.label}>
          <span className="bars-label">{bar.label}</span>
          <span className="numeric">{bar.text}</span>
          <span className="bars-track">
            <span
              className="bars-fill"
              style={{ inlineSize: `${String(largest > 0 ? (bar.value / largest) * 100 : 0)}%` }}
            />
          </span>
        </li>
      ))}
    </ul>
  );
}
