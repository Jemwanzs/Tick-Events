import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { createBrowserRouter, RouterProvider } from 'react-router';

import { currentLocale } from '../shared/i18n';
import { routes } from './routes';
import '@fontsource-variable/outfit/index.css';
import '../styles/tokens.css';
import '../styles/tailwind.css';

const root = document.getElementById('root');
if (!root) throw new Error('The page has no root element');

// Screen readers and hyphenation follow the language the text is in.
document.documentElement.lang = currentLocale();

createRoot(root).render(
  <StrictMode>
    <QueryClientProvider client={new QueryClient()}>
      <RouterProvider router={createBrowserRouter(routes)} />
    </QueryClientProvider>
  </StrictMode>,
);
