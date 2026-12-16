import type { ReactNode } from 'react';

import { t } from '../i18n';

/** A record's facts. A missing value says so, rather than leaving a gap. */
export function DescriptionList({
  items,
}: {
  items: readonly { label: string; value: ReactNode }[];
}): ReactNode {
  return (
    <dl className="description-list">
      {items.map(({ label, value }) => (
        <div key={label}>
          <dt>{label}</dt>
          <dd>
            {value === undefined || value === null || value === '' ? (
              <span className="muted">{t('facts.missing')}</span>
            ) : (
              value
            )}
          </dd>
        </div>
      ))}
    </dl>
  );
}
