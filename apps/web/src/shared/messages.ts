/** All user-facing text. Phase 02 moves this into the translation library. */
export const messages = {
  product: "Tick'Events",
  loading: 'Loading…',
  goHome: 'Go to the home page',
  home: {
    slogan: 'Create. Connect. Experience.',
    notice: 'This site is under development.',
  },
  notFound: {
    title: 'Page not found',
    body: 'The address may be wrong, or the page may have moved.',
  },
  crash: {
    title: 'Something went wrong',
    body: 'This page could not be shown. Go to the home page and try again.',
  },
  systemStatus: {
    title: 'System status',
    checking: 'Checking the connection…',
    connected: 'The API and database are connected.',
    failed: 'The API or database could not be reached.',
    reference: 'Reference',
    tryAgain: 'Try again',
    product: 'Product',
    environment: 'Environment',
    schemaVersion: 'Database schema version',
    databaseTime: 'Database time (UTC)',
  },
} as const;
