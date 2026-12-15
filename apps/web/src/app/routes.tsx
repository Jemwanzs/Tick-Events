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

// Developer previews of the layouts, outside the public frame. Not in normal builds.
const layoutPreviews: RouteObject[] = __DIAGNOSTICS__
  ? (
      [
        ['preview/public/:section?', 'PublicPreview'],
        ['preview/workspace/:section?', 'WorkspacePreview'],
        ['preview/console/:section?', 'ConsolePreview'],
        ['preview/attendee/:section?', 'AttendeePreview'],
        ['preview/scanner', 'ScannerPreview'],
      ] as const
    ).map(([path, name]) => ({
      path,
      errorElement: <ErrorPage />,
      hydrateFallbackElement: <Loading />,
      lazy: async () => {
        const previews = await import('../features/gallery/layout-previews');
        return { Component: previews[name] };
      },
    }))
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
  // More specific than the catch-all above, so they match first wherever they are listed.
  ...layoutPreviews,
];
