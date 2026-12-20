import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { createMemoryRouter, RouterProvider, type RouteObject } from 'react-router';
import { afterEach, beforeEach, expect, test, vi } from 'vitest';

import { routes } from './routes';
import { apiGet } from '../shared/api/client';

const fetchMock = vi.fn<typeof fetch>();

beforeEach(() => {
  vi.stubGlobal('fetch', fetchMock);
  // jsdom has no scrolling.
  vi.stubGlobal('scrollTo', vi.fn());
});

afterEach(() => {
  cleanup();
  fetchMock.mockReset();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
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
  ['a success with the wrong content', () => json({ product: 'x', schemaVersion: 'one' })],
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

const states = () =>
  within(screen.getByRole('main'))
    .getAllByRole('listitem')
    .map((row) => row.textContent);

test('the home page blames the database only when the API answered', async () => {
  fetchMock.mockReturnValueOnce(
    json({ title: 'x', status: 503, code: 'UNAVAILABLE', requestId: 'ref-123' }, 503),
  );
  open('/');
  expect(await screen.findByText('ref-123')).toBeTruthy();
  expect(states()).toEqual([
    expect.stringMatching(/^Frontend.*Connected$/),
    expect.stringMatching(/^Backend.*Connected$/),
    expect.stringMatching(/^Database.*Unavailable$/),
  ]);

  fetchMock.mockRejectedValueOnce(new TypeError('offline'));
  fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
  await waitFor(() => {
    expect(states()).toEqual([
      expect.stringMatching(/^Frontend.*Connected$/),
      expect.stringMatching(/^Backend.*Unavailable$/),
      expect.stringMatching(/^Database.*Not checked$/),
    ]);
  });
});

test('the home page hides the panel where the API does not offer the check', async () => {
  fetchMock.mockReturnValue(json({ title: 'x', status: 404, code: 'NOT_FOUND' }, 404));
  open('/');
  expect(await screen.findByRole('heading', { name: 'Development foundation' })).toBeTruthy();
  await waitFor(() => {
    expect(screen.queryByRole('heading', { name: 'Development foundation' })).toBeNull();
  });
  expect(screen.getByRole('heading', { name: 'Great experiences start here.' })).toBeTruthy();
});

test('gives up on an answer that never comes', async () => {
  const timeLimit = new AbortController();
  vi.spyOn(AbortSignal, 'timeout').mockReturnValue(timeLimit.signal);
  fetchMock.mockImplementation(
    (_, options) =>
      new Promise((_resolve, reject) => {
        options?.signal?.addEventListener('abort', () => {
          reject(new DOMException('aborted', 'AbortError'));
        });
      }),
  );
  const answer = apiGet('/api/v1/status', (body) => typeof body.status === 'string');
  timeLimit.abort();
  await expect(answer).rejects.toMatchObject({ code: 'TIMEOUT', status: undefined });
});

test('a page that crashes keeps the header and shows no technical detail', async () => {
  vi.spyOn(console, 'error').mockImplementation(() => undefined);
  const [layout] = routes;
  const [pages] = layout?.children ?? [];
  const Broken = () => {
    throw new Error('secret detail');
  };
  const broken = [
    { ...layout, children: [{ ...pages, children: [{ path: 'broken', element: <Broken /> }] }] },
  ] as RouteObject[];
  render(<RouterProvider router={createMemoryRouter(broken, { initialEntries: ['/broken'] })} />);
  expect(await screen.findByRole('heading', { name: 'Something went wrong' })).toBeTruthy();
  expect(screen.getByRole('img', { name: "Tick'Events" })).toBeTruthy();
  expect(screen.queryByText(/secret detail/)).toBeNull();
});
