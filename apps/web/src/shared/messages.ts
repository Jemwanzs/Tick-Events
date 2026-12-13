/** All user-facing text. Phase 02 moves this into the translation library. */
export const messages = {
  product: "Tick'Events",
  slogan: 'Create. Connect. Experience.',
  ownership: 'A product of SyncScore Limited.',
  skipToContent: 'Skip to content',
  loading: 'Loading…',
  goHome: 'Go to the home page',
  theme: {
    label: 'Theme',
    system: 'Auto theme',
    light: 'Light theme',
    dark: 'Dark theme',
  },
  home: {
    title: 'Great experiences start here.',
    introduction:
      'Create, connect and experience events through one intelligent, secure and seamlessly connected platform.',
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
  unavailable: {
    body: 'This may be temporary. We keep checking, or you can try now.',
    reference: 'Reference',
    tryAgain: 'Try again',
  },
  systemStatus: {
    title: 'System status',
    panelTitle: 'Development foundation',
    checking: 'Checking the connection…',
    connected: 'The API and database are connected.',
    failed: 'The API or database could not be reached.',
    details: 'Connection details',
    frontend: 'Frontend',
    backend: 'Backend',
    database: 'Database',
    states: {
      ok: 'Connected',
      failed: 'Unavailable',
      checking: 'Checking…',
      unknown: 'Not checked',
    },
    product: 'Product',
    environment: 'Environment',
    schemaVersion: 'Database schema version',
    databaseTime: 'Database time (UTC)',
  },
  gallery: {
    title: 'Component gallery',
    introduction:
      'Tokens and components for developers. Developer builds only; visitors never see this page.',
    colours: 'Colours',
    type: 'Type scale',
    typeSample: 'Create. Connect. Experience.',
    components: 'Components',
    sampleNotice: 'Sample content, for checking behaviour only.',
    openDialog: 'Open sample dialog',
    dialogTitle: 'Sample dialog',
    dialogBody: 'Focus stays inside until the dialog closes, then returns to the button.',
    close: 'Close',
  },
} as const;
