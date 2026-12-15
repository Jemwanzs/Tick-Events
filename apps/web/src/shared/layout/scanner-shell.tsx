import { useSyncExternalStore, type ReactNode } from 'react';

import { t } from '../i18n';
import { CircleCheck, CircleX, TriangleAlert, Wifi, WifiOff } from '../ui/icons';
import { ThemeSelect } from '../ui/theme-select';
import { useFocusMainOnNavigate } from './nav';

/**
 * The scanner frame (P003 §16, ACCESS_CONTROL). One job, so no menu: the event,
 * gate and session are always in view, with the connection state. Large type and
 * strong contrast for bright sun, dark halls and long queues.
 *
 * This is a layout only. It has no camera and validates nothing (D-012); online
 * validation arrives with Access Control in Phase 10.
 */
export function ScannerShell({
  details,
  exit,
  children,
}: {
  /** Event, gate and session, as label and value pairs. */
  details: readonly { label: string; value: string }[];
  /** A way out of the scanner, at the start of the bar. */
  exit?: ReactNode;
  children: ReactNode;
}): ReactNode {
  useFocusMainOnNavigate();
  return (
    <div className="scanner-shell">
      <a className="skip-link" href="#main">
        {t('skipToContent')}
      </a>
      <header className="scanner-header">
        <div className="scanner-bar">
          {exit}
          <p className="scanner-title">{t('scanner.title')}</p>
          <NetworkStatus />
          <ThemeSelect />
        </div>
        <dl className="scanner-details">
          {details.map(({ label, value }) => (
            <div key={label}>
              <dt>{label}</dt>
              <dd>{value}</dd>
            </div>
          ))}
        </dl>
      </header>
      <main id="main" tabIndex={-1} className="scanner-main">
        {children}
      </main>
    </div>
  );
}

function subscribe(onChange: () => void): () => void {
  window.addEventListener('online', onChange);
  window.addEventListener('offline', onChange);
  return () => {
    window.removeEventListener('online', onChange);
    window.removeEventListener('offline', onChange);
  };
}

/** Whether the browser reports a network connection. It cannot prove the server is reachable. */
export function useOnline(): boolean {
  return useSyncExternalStore(subscribe, () => navigator.onLine);
}

/** The connection state in words and an icon, never colour alone. */
export function NetworkStatus(): ReactNode {
  const online = useOnline();
  const Icon = online ? Wifi : WifiOff;
  return (
    <p className="network-status" data-online={online} role="status">
      <Icon className="network-status-icon" />
      <span>{online ? t('scanner.online') : t('scanner.offline')}</span>
    </p>
  );
}

export type AdmissionOutcome = 'admit' | 'already-used' | 'rejected' | 'offline';

/**
 * A scan result that fills the space: an icon, one short instruction, a reason
 * and colour, so it reads at arm's length and without colour vision. Only
 * "admit" is green. With no connection nothing can be checked, so the screen says
 * so and never shows green (ACCESS_CONTROL, Network failure).
 */
export function AdmissionResult({
  outcome,
  when = '',
  gate = '',
  note,
}: {
  outcome: AdmissionOutcome;
  /** For an earlier admission: its time, already formatted in the event's time zone. */
  when?: string;
  gate?: string;
  /** A line above the result, such as a demonstration label. */
  note?: ReactNode;
}): ReactNode {
  const content = {
    admit: {
      Icon: CircleCheck,
      title: t('scanner.result.admit'),
      reason: t('scanner.result.valid'),
    },
    'already-used': {
      Icon: CircleX,
      title: t('scanner.result.deny'),
      reason: t('scanner.result.alreadyUsed', { when, gate }),
    },
    rejected: {
      Icon: CircleX,
      title: t('scanner.result.deny'),
      reason: t('scanner.result.notValid'),
    },
    offline: {
      Icon: TriangleAlert,
      title: t('scanner.result.noConnection'),
      reason: t('scanner.result.cannotCheck'),
    },
  }[outcome];
  const { Icon } = content;
  return (
    <div className="admission-result" data-outcome={outcome} role="status">
      {note}
      <Icon className="admission-result-icon" />
      <p className="admission-result-title">{content.title}</p>
      <p className="admission-result-reason">{content.reason}</p>
      {/* Only these can be overridden, and only by a supervisor with a reason (D-230). */}
      {outcome === 'already-used' && <p>{t('scanner.result.supervisor')}</p>}
    </div>
  );
}
