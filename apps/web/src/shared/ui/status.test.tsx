import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';

import { InlineAlert, ProgressBar, Skeleton } from './status';
import { dismissToast, showToast, ToastRegion } from './toast';

// Toasts live in one shared list, so each test starts with it empty.
function clearToasts() {
  for (let id = 0; id < 100; id += 1) dismissToast(id);
}

beforeEach(() => {
  vi.useFakeTimers();
});

afterEach(() => {
  act(clearToasts);
  cleanup();
  vi.useRealTimers();
});

test('toasts go into a polite or an assertive live region', () => {
  render(<ToastRegion />);
  const [polite, assertive] = screen.getAllByRole('list');
  expect(polite?.getAttribute('aria-live')).toBe('polite');
  expect(assertive?.getAttribute('aria-live')).toBe('assertive');

  act(() => {
    showToast('Saved.', 'success');
    showToast('Could not save.', 'error');
  });
  expect(polite?.textContent).toContain('Saved.');
  expect(assertive?.textContent).toContain('Could not save.');
});

test('a toast leaves after its time, unless the pointer or focus is on it', () => {
  render(<ToastRegion />);
  act(() => {
    showToast('Saved.');
  });
  const region = screen.getByRole('region', { name: 'Notifications' });

  fireEvent.pointerEnter(region);
  act(() => {
    vi.advanceTimersByTime(20_000);
  });
  expect(screen.queryByText('Saved.')).not.toBeNull();

  fireEvent.pointerLeave(region);
  act(() => {
    vi.advanceTimersByTime(7_000);
  });
  expect(screen.queryByText('Saved.')).toBeNull();
});

test('a toast can be dismissed, and only three show at once', () => {
  render(<ToastRegion />);
  act(() => {
    for (const word of ['one', 'two', 'three', 'four']) showToast(word);
  });
  expect(screen.queryByText('one')).toBeNull();
  expect(screen.getAllByRole('listitem')).toHaveLength(3);

  const dismiss = screen.getAllByRole('button', { name: 'Dismiss' })[0];
  act(() => {
    dismiss?.click();
  });
  expect(screen.queryByText('two')).toBeNull();
  act(() => {
    vi.advanceTimersByTime(10_000);
  });
  expect(screen.queryAllByRole('listitem')).toHaveLength(0);
});

test('an alert is announced only when asked, and errors interrupt', () => {
  render(
    <>
      <InlineAlert title="Quiet" />
      <InlineAlert title="Saved" tone="success" announce />
      <InlineAlert title="Failed" tone="error" announce />
    </>,
  );
  expect(screen.getByText('Quiet').closest('[role]')).toBeNull();
  expect(screen.getByRole('status').textContent).toContain('Saved');
  expect(screen.getByRole('alert').textContent).toContain('Failed');
});

test('a progress bar states its value in words as well as width', () => {
  render(
    <>
      <ProgressBar label="Importing" value={30} />
      <ProgressBar label="Uploading" value={3} max={8} valueText="3 of 8 files" />
      <ProgressBar label="Preparing" />
    </>,
  );
  const importing = screen.getByRole('progressbar', { name: 'Importing' });
  expect(importing.getAttribute('aria-valuenow')).toBe('30');
  expect(importing.getAttribute('aria-valuetext')).toBe('30%');
  expect(
    screen.getByRole('progressbar', { name: 'Uploading' }).getAttribute('aria-valuetext'),
  ).toBe('3 of 8 files');
  const preparing = screen.getByRole('progressbar', { name: 'Preparing' });
  expect(preparing.hasAttribute('aria-valuenow')).toBe(false);
});

test('a skeleton is one "Loading…" to screen readers', () => {
  render(<Skeleton lines={4} />);
  expect(screen.getByRole('status').textContent).toBe('Loading…');
});
