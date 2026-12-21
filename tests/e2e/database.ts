import pg from 'pg';

function setting(name: string): string {
  const value = process.env[name];
  if (!value) throw new Error(`${name} is not set. Run the tests with: npm run test:e2e`);
  return value;
}

async function asAdmin<T>(work: (admin: pg.Client) => Promise<T>): Promise<T> {
  const url = new URL(setting('TEST_ADMIN_DATABASE_URL'));
  url.pathname = new URL(setting('DATABASE_URL')).pathname;
  const admin = new pg.Client({ connectionString: url.href });
  await admin.connect();
  try {
    return await work(admin);
  } finally {
    await admin.end();
  }
}

/**
 * Makes it 16 minutes ago that this person showed who they are, one more than the API
 * accepts for a change that matters. Only in the database made for this run of the tests.
 */
export async function letConfirmationLapse(email: string): Promise<void> {
  await asAdmin(async (admin) => {
    const { rowCount } = await admin.query(
      `UPDATE sessions SET confirmed_at = now() - interval '16 minutes'
       WHERE user_id = (SELECT id FROM users WHERE email = $1)`,
      [email],
    );
    if (!rowCount) throw new Error('This person has no session');
  });
}

/**
 * Makes a new workspace active, as staff will once they have checked it (P05). Only the
 * database's owner may; the application may not.
 */
export async function activateWorkspace(id: string): Promise<void> {
  await asAdmin(async (admin) => {
    const { rowCount } = await admin.query(
      `UPDATE tenants SET status = 'active', version = version + 1 WHERE id = $1 AND status = 'draft'`,
      [id],
    );
    if (!rowCount) throw new Error('No such draft workspace');
  });
}
