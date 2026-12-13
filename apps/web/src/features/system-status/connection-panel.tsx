import type { ReactNode } from 'react';
import { Link } from 'react-router';

import { messages } from '../../shared/messages';
import { ServiceUnavailable } from '../../shared/ui/feedback';
import { summary, useConnection, type CheckState } from './use-connection';

const text = messages.systemStatus;

const icons: Record<CheckState, string> = {
  ok: 'm7 12.5 3.5 3.5L17 9',
  failed: 'm8.5 8.5 7 7m0-7-7 7',
  checking: 'M12 7.5V12l3 2',
  unknown: 'M8 12h8',
};

function Check({ name, detail, state }: { name: string; detail: string; state: CheckState }) {
  return (
    <li>
      <span className="check-name">
        {name}
        <small>{detail}</small>
      </span>
      <span className="state" data-state={state}>
        <svg
          viewBox="0 0 24 24"
          fill="none"
          stroke="currentColor"
          strokeWidth="2"
          strokeLinecap="round"
          strokeLinejoin="round"
          aria-hidden="true"
        >
          <circle cx="12" cy="12" r="9" />
          <path d={icons[state]} />
        </svg>
        {text.states[state]}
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
        <h2 id="connection-heading">{text.panelTitle}</h2>
        {/* Always present, so that screen readers announce each change. */}
        <p role="status">{text[result]}</p>
      </div>
      <ul className="check-list">
        {/* This code is running, so the frontend works. */}
        <Check name={text.frontend} detail="React · Vite · TypeScript" state="ok" />
        <Check name={text.backend} detail="Rust API" state={connection.backend} />
        <Check name={text.database} detail="PostgreSQL" state={connection.database} />
      </ul>
      {result === 'failed' && (
        <ServiceUnavailable reference={connection.reference} onRetry={connection.retry} />
      )}
      <p className="muted">
        <Link to="/system-status">{text.details}</Link>
      </p>
    </section>
  );
}
