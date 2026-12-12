import type { ReactNode } from 'react';
import { Link } from 'react-router';

import { messages } from './messages';
import { Page } from './page';

export function NotFoundPage(): ReactNode {
  return (
    <Page title={messages.notFound.title}>
      <p>{messages.notFound.body}</p>
      <p>
        <Link to="/">{messages.goHome}</Link>
      </p>
    </Page>
  );
}
