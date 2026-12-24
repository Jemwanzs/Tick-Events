import type { ReactNode } from 'react';

import { currentLocale } from '../../shared/i18n';
import { tc } from '../../shared/i18n/console';
import { DescriptionList } from '../../shared/ui/description-list';
import { TextLink } from '../../shared/ui/link';
import { consoleBase } from './console-area';
import { ConsolePage, staffRoleName } from './console-page';
import { useConsole } from './use-console';

/**
 * Who is here and what they can open. Figures arrive with the dashboard (P04-M8), each
 * with a source; until then the page shows none rather than zeros.
 */
export function HomePage(): ReactNode {
  const { access, groups } = useConsole();
  const areas = groups.flatMap(({ items }) => items).filter(({ to }) => to !== consoleBase);
  const roles = new Intl.ListFormat(currentLocale(), { type: 'unit' }).format(
    access.roles.map(staffRoleName),
  );
  return (
    <ConsolePage title={tc('console.name')} lead={tc('console.home.lead')}>
      <DescriptionList items={[{ label: tc('console.home.roles'), value: roles }]} />
      <section className="stack" aria-labelledby="console-open">
        <h2 id="console-open">{tc('console.home.open')}</h2>
        {areas.length === 0 ? (
          <p className="measure">{tc('console.home.nothing')}</p>
        ) : (
          <ul className="stack">
            {areas.map(({ id, to, label }) => (
              <li key={id}>
                <TextLink to={to}>{label}</TextLink>
              </li>
            ))}
          </ul>
        )}
      </section>
      <p className="measure muted">{tc('console.home.checked')}</p>
    </ConsolePage>
  );
}
