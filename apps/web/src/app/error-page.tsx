import { useEffect, type ReactNode } from 'react';
import { useRouteError } from 'react-router';

import { messages } from '../shared/messages';
import { Page } from '../shared/page';

/** Shown when a page fails to load or draw. Never shows the technical detail. */
export function ErrorPage(): ReactNode {
  const error = useRouteError();
  useEffect(() => {
    console.error(error);
  }, [error]);
  return (
    <Page title={messages.crash.title}>
      <p>{messages.crash.body}</p>
      <p>
        {/* A full page load clears whatever state caused the fault. */}
        <a href="/">{messages.goHome}</a>
      </p>
    </Page>
  );
}
