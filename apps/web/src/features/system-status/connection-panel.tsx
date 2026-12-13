import type { ReactNode } from 'react';
import { Link } from 'react-router';

import { td } from '../../shared/i18n/developer';
import { ServiceUnavailable } from '../../shared/ui/feedback';
import { CircleCheck, CircleMinus, CircleX, Clock, type Icon } from '../../shared/ui/icons';
import { summary, useConnection, type CheckState } from './use-connection';

// The shape differs by state as well as the colour.
const icons: Record<CheckState, Icon> = {
  ok: CircleCheck,
  failed: CircleX,
  checking: Clock,
  unknown: CircleMinus,
};

function Check({ name, detail, state }: { name: string; detail: string; state: CheckState }) {
  const StateIcon = icons[state];
  return (
    <li>
      <span className="check-name">
        {name}
        <small>{detail}</small>
      </span>
      <span className="state" data-state={state}>
        <StateIcon />
        {td(`systemStatus.states.${state}`)}
      </span>
    </li>
  );
}

export default function ConnectionPanel(): ReactNode {
  const connection = useConnection();
  if (connection.notOffered) return null;
  const result = summary(connection);
  return (
    <section className="card" aria-labelledby="connection-heading">
      <div className="stack">
        <h2 id="connection-heading">{td('systemStatus.panelTitle')}</h2>
        {/* Always present, so that screen readers announce each change. */}
        <p role="status">{td(`systemStatus.${result}`)}</p>
      </div>
      <ul className="check-list">
        {/* This code is running, so the frontend works. */}
        <Check name={td('systemStatus.frontend')} detail="React · Vite · TypeScript" state="ok" />
        <Check name={td('systemStatus.backend')} detail="Rust API" state={connection.backend} />
        <Check name={td('systemStatus.database')} detail="PostgreSQL" state={connection.database} />
      </ul>
      {result === 'failed' && (
        <ServiceUnavailable reference={connection.reference} onRetry={connection.retry} />
      )}
      <p className="muted">
        <Link to="/system-status">{td('systemStatus.details')}</Link>
      </p>
    </section>
  );
}
