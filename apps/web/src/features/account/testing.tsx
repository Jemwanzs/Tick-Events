import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import {
  cleanup,
  configure,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from '@testing-library/react';
import { createMemoryRouter, RouterProvider } from 'react-router';
import { afterEach, beforeEach, expect, vi } from 'vitest';

import { routes } from '../../app/routes';

/** For the tests of the account pages: the whole app, with an API that answers as told. */

interface Sent {
  method: string;
  path: string;
  body: unknown;
}

export const PASSWORD = 'harbour lamp seven kites';
export const ada = {
  id: 'person-1',
  email: 'ada@example.org',
  details: { firstName: 'Ada', language: 'en', timeZone: 'Asia/Tokyo' },
  staff: false,
};

// The first visit to a page loads its code, which is slow on a busy computer.
configure({ asyncUtilTimeout: 10_000 });
vi.setConfig({ testTimeout: 20_000 });

/** Requests for a change, and the addresses that were read. */
export const sent: Sent[] = [];
export const asked: string[] = [];
/** What the API answers, by method and path. Nobody is signed in unless a test says so. */
export const answers: Record<string, () => Response | Promise<Response>> = {};

export const done = (status = 204) => new Response(null, { status });
export const problem = (
  status: number,
  code: string,
  extra: object = {},
  headers: Record<string, string> = {},
) => Response.json({ title: 'x', status, code, requestId: 'ref-1', ...extra }, { status, headers });

beforeEach(() => {
  sent.length = 0;
  asked.length = 0;
  for (const key of Object.keys(answers)) Reflect.deleteProperty(answers, key);
  answers['GET /api/v1/account'] = () => problem(401, 'NOT_SIGNED_IN');
  // No legal document asks for acceptance unless a test says so.
  answers['GET /api/v1/legal'] = () => Response.json({ items: [] });
  answers['GET /api/v1/account/legal'] = () => Response.json({ pending: [], accepted: [] });
  vi.stubGlobal('scrollTo', vi.fn());
  // jsdom has no layout, so nothing ever changes size.
  vi.stubGlobal(
    'ResizeObserver',
    class {
      observe = vi.fn();
      unobserve = vi.fn();
      disconnect = vi.fn();
    },
  );
  vi.stubGlobal('fetch', async (path: string, options: RequestInit = {}) => {
    const method = options.method ?? 'GET';
    const body =
      typeof options.body === 'string' ? (JSON.parse(options.body) as unknown) : undefined;
    if (method === 'GET') asked.push(path);
    else sent.push({ method, path, body });
    const answer = answers[`${method} ${path}`];
    if (!answer) throw new Error(`no answer for ${method} ${path}`);
    return await answer();
  });
});

afterEach(() => {
  cleanup();
  vi.unstubAllGlobals();
});

export function open(path: string) {
  const router = createMemoryRouter(routes, { initialEntries: [path] });
  const client = new QueryClient();
  render(
    <QueryClientProvider client={client}>
      <RouterProvider router={router} />
    </QueryClientProvider>,
  );
  return { router, client };
}

export const heading = (name: string) => screen.findByRole('heading', { level: 1, name });
export const field = (label: string | RegExp) => screen.getByLabelText<HTMLInputElement>(label);
export const type = (label: string | RegExp, value: string) => {
  fireEvent.change(field(label), { target: { value } });
};
export const press = (name: string) => {
  fireEvent.click(within(screen.getByRole('main')).getByRole('button', { name }));
};

/** Focus moves just after a step appears. */
export const focusOn = (element: () => HTMLElement) =>
  waitFor(() => {
    expect(document.activeElement).toBe(element());
  });
