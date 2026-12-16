import { act, cleanup, render, screen } from '@testing-library/react';
import { createMemoryRouter, RouterProvider } from 'react-router';
import { afterEach, expect, test } from 'vitest';

import {
  attendeeLinks,
  consoleGroups,
  itemsOf,
  workspaceGroups,
  workspacePrimary,
} from '../../features/gallery/preview-menus';
import { Breadcrumbs } from './page-header';
import { AdmissionResult, NetworkStatus } from './scanner-shell';

afterEach(cleanup);

test('the workspace menu offers each of the twenty modules exactly once (P003 §13)', () => {
  const ids = itemsOf(workspaceGroups).map((item) => item.id);
  const modules = Array.from(
    { length: 20 },
    (_, index) => `M${String(index + 1).padStart(2, '0')}`,
  );
  expect([...ids].sort()).toEqual(modules);
  expect(workspaceGroups.map((group) => group.id)).toEqual([
    'overview',
    'events',
    'ticketing',
    'operations',
    'growth',
    'finance',
    'administration',
  ]);
  // The phone bar only points at modules that are in the menu.
  for (const item of workspacePrimary) expect(ids).toContain(item.id);
});

test('menu ids, paths and group ids are unique', () => {
  for (const menu of [workspaceGroups, consoleGroups]) {
    const items = itemsOf(menu);
    expect(new Set(items.map((item) => item.id)).size).toBe(items.length);
    expect(new Set(items.map((item) => item.to)).size).toBe(items.length);
    expect(new Set(menu.map((group) => group.id)).size).toBe(menu.length);
  }
  expect(itemsOf(consoleGroups)).toHaveLength(18);
  expect(consoleGroups).toHaveLength(5);
  // The attendee bar has room for five and no More menu.
  expect(attendeeLinks.length).toBeLessThanOrEqual(5);
});

test('breadcrumbs link the trail and mark the current page without a link', async () => {
  const router = createMemoryRouter([
    {
      path: '*',
      element: <Breadcrumbs crumbs={[{ label: 'Dashboard', to: '/' }, { label: 'Orders' }]} />,
    },
  ]);
  render(<RouterProvider router={router} />);
  const trail = await screen.findByRole('navigation', { name: 'Breadcrumb' });
  expect(trail.querySelectorAll('li')).toHaveLength(2);
  expect(screen.getByRole('link', { name: 'Dashboard' }).getAttribute('href')).toBe('/');
  const current = screen.getByText('Orders');
  expect(current.getAttribute('aria-current')).toBe('page');
  expect(current.closest('a')).toBeNull();
});

test('each scan result says what to do in words, and only admit says admit', () => {
  const { rerender } = render(<AdmissionResult outcome="admit" />);
  expect(screen.getByText('Admit')).toBeTruthy();
  expect(screen.getByText('Valid ticket')).toBeTruthy();

  rerender(<AdmissionResult outcome="already-used" when="19:42" gate="Gate B" />);
  expect(screen.getByText('Do not admit')).toBeTruthy();
  expect(screen.getByText('Already used at 19:42, Gate B')).toBeTruthy();
  expect(screen.getByText(/supervisor can override/)).toBeTruthy();

  // An unknown or invalid ticket cannot be overridden (D-230).
  rerender(<AdmissionResult outcome="rejected" />);
  expect(screen.getByText('Not a valid ticket')).toBeTruthy();
  expect(screen.queryByText(/supervisor/)).toBeNull();

  // Nothing was checked, so nothing may look like admission.
  rerender(<AdmissionResult outcome="offline" />);
  expect(screen.queryByText('Admit')).toBeNull();
  expect(screen.getByText(/Do not admit anyone/)).toBeTruthy();
});

test('the connection state follows the browser and is said in words', () => {
  const online = Object.getOwnPropertyDescriptor(Navigator.prototype, 'onLine');
  let value = true;
  Object.defineProperty(navigator, 'onLine', { configurable: true, get: () => value });
  try {
    render(<NetworkStatus />);
    expect(screen.getByRole('status').textContent).toBe('Online');
    act(() => {
      value = false;
      window.dispatchEvent(new Event('offline'));
    });
    expect(screen.getByRole('status').textContent).toBe('No connection');
  } finally {
    delete (navigator as { onLine?: boolean }).onLine;
    if (online) Object.defineProperty(Navigator.prototype, 'onLine', online);
  }
});
