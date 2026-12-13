import type { RouteObject } from 'react-router';

import { HomePage } from '../features/home/home-page';
import { NotFoundPage } from '../shared/not-found-page';
import { Loading } from '../shared/ui/feedback';
import { ErrorPage } from './error-page';
import { Layout } from './layout';

const developerPages: RouteObject[] = __DIAGNOSTICS__
  ? [
      {
        path: 'system-status',
        lazy: async () => {
          const page = await import('../features/system-status/system-status-page');
          return { Component: page.SystemStatusPage };
        },
      },
      {
        path: 'gallery',
        lazy: async () => {
          const page = await import('../features/gallery/gallery-page');
          return { Component: page.GalleryPage };
        },
      },
    ]
  : [];

export const routes: RouteObject[] = [
  {
    element: <Layout />,
    errorElement: <ErrorPage />,
    hydrateFallbackElement: <Loading />,
    children: [
      {
        // Keeps the header and footer when a single page fails.
        errorElement: <ErrorPage />,
        children: [
          { index: true, element: <HomePage /> },
          ...developerPages,
          { path: '*', element: <NotFoundPage /> },
        ],
      },
    ],
  },
];
