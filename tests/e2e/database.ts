import pg from 'pg';

function setting(name: string): string {
  const value = process.env[name];
  if (!value) throw new Error(`${name} is not set. Run the tests with: npm run test:e2e`);
  return value;
}

/**
 * Makes it 16 minutes ago that this person showed who they are, one more than the API
 * accepts for a change that matters. Only in the database made for this run of the tests.
 */
export async function letConfirmationLapse(email: string): Promise<void> {
  const url = new URL(setting('TEST_ADMIN_DATABASE_URL'));
  url.pathname = new URL(setting('DATABASE_URL')).pathname;
  const admin = new pg.Client({ connectionString: url.href });
  await admin.connect();
  try {
    const { rowCount } = await admin.query(
      `UPDATE sessions SET confirmed_at = now() - interval '16 minutes'
       WHERE user_id = (SELECT id FROM users WHERE email = $1)`,
      [email],
    );
    if (!rowCount) throw new Error('This person has no session');
  } finally {
    await admin.end();
  }
}
