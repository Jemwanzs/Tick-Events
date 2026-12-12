import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { createMemoryRouter, RouterProvider } from 'react-router';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';

import { routes } from '../../app/routes';

const fetchMock = vi.fn<typeof fetch>();

beforeEach(() => {
  vi.stubGlobal('fetch', fetchMock);
});

afterEach(() => {
  cleanup();
  fetchMock.mockReset();
  vi.unstubAllGlobals();
});

function open(path: string) {
  render(
    <QueryClientProvider client={new QueryClient()}>
      <RouterProvider router={createMemoryRouter(routes, { initialEntries: [path] })} />
    </QueryClientProvider>,
  );
}

const json = (body: unknown, status = 200) => Promise.resolve(Response.json(body, { status }));

const connected = {
  product: 'from-the-api',
  environment: 'development',
  schemaVersion: 1,
  databaseTime: '2027-02-20T06:00:00Z',
};

test('shows progress, then the values returned by the API', async () => {
  let answer: (response: Response) => void = () => undefined;
  fetchMock.mockReturnValue(new Promise((resolve) => (answer = resolve)));
  open('/system-status');
  expect(await screen.findByText('Checking the connection…')).toBeTruthy();

  answer(Response.json(connected));
  expect(await screen.findByText('from-the-api')).toBeTruthy();
  expect(screen.getByRole('status').textContent).toBe('The API and database are connected.');
});

test('explains a failure, shows the reference and recovers on retry', async () => {
  fetchMock.mockReturnValueOnce(
    json({ title: 'x', status: 503, code: 'UNAVAILABLE', requestId: 'ref-123' }, 503),
  );
  open('/system-status');
  expect(await screen.findByText('ref-123')).toBeTruthy();
  expect(screen.getByRole('status').textContent).toBe('The API or database could not be reached.');

  fetchMock.mockReturnValueOnce(json(connected));
  fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
  expect(await screen.findByText('from-the-api')).toBeTruthy();
});

test.each([
  ['no network', () => Promise.reject(new TypeError('offline'))],
  ['a proxy page instead of JSON', () => Promise.resolve(new Response('<html>', { status: 502 }))],
  ['a success that is not JSON', () => Promise.resolve(new Response('<html>'))],
])('treats %s as a failure', async (_, respond) => {
  fetchMock.mockImplementation(respond);
  open('/system-status');
  expect(await screen.findByRole('button', { name: 'Try again' })).toBeTruthy();
});

test('looks like a missing page where the API does not offer it', async () => {
  fetchMock.mockReturnValue(json({ title: 'Not found', status: 404, code: 'NOT_FOUND' }, 404));
  open('/system-status');
  expect(await screen.findByRole('heading', { name: 'Page not found' })).toBeTruthy();
});

test('unknown addresses show the not-found page', async () => {
  open('/nothing-here');
  expect(await screen.findByRole('heading', { name: 'Page not found' })).toBeTruthy();
});
