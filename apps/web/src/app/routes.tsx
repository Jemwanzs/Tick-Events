import type { RouteObject } from 'react-router';

import { NotFoundPage } from '../shared/not-found-page';
import { ErrorPage, HomePage, LoadingPage } from './pages';

export const routes: RouteObject[] = [
  {
    errorElement: <ErrorPage />,
    hydrateFallbackElement: <LoadingPage />,
    children: [
      { index: true, element: <HomePage /> },
      {
        path: 'system-status',
        lazy: async () => {
          const page = await import('../features/system-status/system-status-page');
          return { Component: page.SystemStatusPage };
        },
      },
      { path: '*', element: <NotFoundPage /> },
    ],
  },
];
