import { useEffect, useRef, useState, useSyncExternalStore, type ReactNode } from 'react';

import { messages } from '../messages';
import { IconButton } from './button';
import { CircleAlert, CircleCheck, Info, X, type Icon } from './icons';

/**
 * Short confirmations after an action, such as "Draft saved". A toast never
 * carries the only copy of something important: errors that need action belong
 * next to their cause (InlineAlert, field errors).
 *
 * Timing (WCAG 2.2.1): a toast stays for 6 seconds, plus time to read longer
 * text; the clock stops while the pointer or focus is in the toast list; every
 * toast has a close button.
 */

export type ToastTone = 'info' | 'success' | 'error';

interface Toast {
  id: number;
  message: string;
  tone: ToastTone;
  remaining: number;
}

const TICK = 250;
let toasts: Toast[] = [];
let nextId = 1;
let hovered = false;
// Read on each tick: a dismissed toast takes focus with it without a blur event.
let region: HTMLElement | null = null;
let timer: ReturnType<typeof setInterval> | undefined;
const listeners = new Set<() => void>();

function publish(next: Toast[]) {
  toasts = next;
  for (const listener of listeners) listener();
  if (toasts.length > 0 && timer === undefined) {
    timer = setInterval(tick, TICK);
  } else if (toasts.length === 0 && timer !== undefined) {
    clearInterval(timer);
    timer = undefined;
  }
}

function tick() {
  if (hovered || region?.matches(':focus-within')) return;
  publish(
    toasts
      .map((toast) => ({ ...toast, remaining: toast.remaining - TICK }))
      .filter((toast) => toast.remaining > 0),
  );
}

/** Shows a toast. Returns its id, for dismissToast. */
export function showToast(message: string, tone: ToastTone = 'info'): number {
  const id = nextId++;
  // About 6 seconds, plus a second for every 120 characters.
  const remaining = 6000 + Math.ceil(message.length / 120) * 1000;
  // At most three at once; the oldest goes first.
  publish([...toasts.slice(-2), { id, message, tone, remaining }]);
  return id;
}

export function dismissToast(id: number): void {
  publish(toasts.filter((toast) => toast.id !== id));
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  return () => listeners.delete(listener);
}

const icons: Record<ToastTone, Icon> = { info: Info, success: CircleCheck, error: CircleAlert };

/**
 * Two live regions, present from the first paint so screen readers are already
 * listening: polite for information, assertive for errors.
 */
export function ToastRegion(): ReactNode {
  const current = useSyncExternalStore(subscribe, () => toasts);
  const [isHovered, setHovered] = useState(false);
  const element = useRef<HTMLElement>(null);

  useEffect(() => {
    hovered = isHovered;
  }, [isHovered]);

  useEffect(() => {
    region = element.current;
    return () => {
      region = null;
    };
  }, []);

  const list = (tones: ToastTone[]) =>
    current
      .filter((toast) => tones.includes(toast.tone))
      .map((toast) => {
        const ToneIcon = icons[toast.tone];
        return (
          <li key={toast.id} className="toast" data-tone={toast.tone}>
            <ToneIcon className="toast-icon" />
            <p className="toast-message">{toast.message}</p>
            <IconButton
              label={messages.actions.dismiss}
              icon={X}
              onClick={() => {
                dismissToast(toast.id);
              }}
            />
          </li>
        );
      });

  return (
    <section
      ref={element}
      className="toast-region"
      aria-label={messages.notifications}
      onPointerEnter={() => {
        setHovered(true);
      }}
      onPointerLeave={() => {
        setHovered(false);
      }}
    >
      <ol className="toast-list" aria-live="polite">
        {list(['info', 'success'])}
      </ol>
      <ol className="toast-list" aria-live="assertive">
        {list(['error'])}
      </ol>
    </section>
  );
}
