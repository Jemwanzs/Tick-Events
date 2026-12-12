import type { ReactNode } from 'react';

import { messages } from './messages';

/** The landmark, main heading and browser title that every page needs. */
export function Page({ title, children }: { title: string; children: ReactNode }): ReactNode {
  return (
    <main>
      <title>{title === messages.product ? title : `${title} | ${messages.product}`}</title>
      <h1>{title}</h1>
      {children}
    </main>
  );
}
