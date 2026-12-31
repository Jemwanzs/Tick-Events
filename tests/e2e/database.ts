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

/**
 * Gives a person exactly these platform roles, as the command and later the console do,
 * and ends their sessions as appointing does. The first time, it records the appointment
 * by the server, as the command does. Only in the database made for this run of the tests.
 */
export async function setStaffRoles(email: string, roles: readonly string[]): Promise<void> {
  await asAdmin(async (admin) => {
    await admin.query('BEGIN');
    await pastTheOwnerRule(admin);
    const { rows } = await admin.query<{ id: string; is_staff: boolean }>(
      'SELECT id, is_staff FROM users WHERE email = $1',
      [email],
    );
    const user = rows[0];
    if (!user) throw new Error('No such person');
    await admin.query('UPDATE users SET is_staff = true WHERE id = $1', [user.id]);
    await admin.query('DELETE FROM staff_roles WHERE user_id = $1', [user.id]);
    for (const role of roles) {
      await admin.query('INSERT INTO staff_roles (user_id, role) VALUES ($1, $2)', [user.id, role]);
    }
    if (!user.is_staff) {
      await admin.query('DELETE FROM sessions WHERE user_id = $1', [user.id]);
      await admin.query(
        `INSERT INTO platform_events (id, action, target_kind, target_id, changes)
         VALUES (gen_random_uuid(), 'staff.appointed', 'user', $1, $2)`,
        [user.id, { role: { from: null, to: roles[0] } }],
      );
    }
    await admin.query('ALTER TABLE staff_roles ENABLE TRIGGER staff_keeps_an_owner');
    await admin.query('COMMIT');
  });
}

/**
 * Puts a platform setting back to a known value and lets any request still open for it
 * expire, so that each test starts from the same place. Only in the database made for
 * this run of the tests.
 */
export async function resetPlatformSetting(key: string, value: number): Promise<void> {
  await asAdmin(async (admin) => {
    const { rows } = await admin.query<{ id: string }>(
      `UPDATE platform_settings SET value = to_jsonb($2::int), version = version + 1
       WHERE key = $1 RETURNING id`,
      [key, value],
    );
    const id = rows[0]?.id;
    if (!id) throw new Error('No such setting');
    await admin.query(
      `UPDATE approval_requests SET wait_until = now() - interval '2 seconds',
         expires_at = now() - interval '1 second'
       WHERE target_kind = 'setting' AND target_id = $1
         AND status IN ('pending', 'returned', 'approved')`,
      [id],
    );
  });
}

/**
 * A workspace with no members yet, as staff set one up. Only in the database made for
 * this run of the tests.
 */
export async function addWorkspace(name: string): Promise<string> {
  return asAdmin(async (admin) => {
    const { rows } = await admin.query<{ id: string }>(
      'INSERT INTO tenants (id, name) VALUES (gen_random_uuid(), $1) RETURNING id',
      [name],
    );
    const id = rows[0]?.id;
    if (!id) throw new Error('No workspace was added');
    return id;
  });
}

/**
 * A published plan version, as publishing does once a second person approves: a 14-day
 * trial, 1,500 UGX a month, five active events and the design studio. Only in the
 * database made for this run of the tests; returns the version's id.
 */
export async function publishTestPlan(reference: string, staff: string): Promise<string> {
  return asAdmin(async (admin) => {
    await admin.query('BEGIN');
    const { rows } = await admin.query<{ plan: string; version: string }>(
      `WITH person AS (SELECT id FROM users WHERE email = $2),
            plan AS (
              INSERT INTO plans (id, reference, created_by, created_at, updated_by, updated_at)
              SELECT gen_random_uuid(), $1, id, now(), id, now() FROM person RETURNING id)
       INSERT INTO plan_versions (id, plan_id, number, name, billing, trial_days, markets,
                                  created_by, created_at, updated_by, updated_at)
       SELECT gen_random_uuid(), plan.id, 1, 'Pilot tier', 'monthly', 14, '{UG}',
              person.id, now(), person.id, now()
         FROM plan, person
       RETURNING plan_id AS plan, id AS version`,
      [reference, staff],
    );
    const version = rows[0]?.version;
    if (!version) throw new Error('No such person');
    await admin.query("INSERT INTO plan_prices VALUES ($1, 'UGX', 1500, 250, 0)", [version]);
    await admin.query(
      `INSERT INTO plan_entitlements VALUES ($1, 'active_events', true, 5),
                                            ($1, 'design_studio', true, NULL)`,
      [version],
    );
    await admin.query(
      `UPDATE plan_versions SET state = 'published', published_by = created_by,
              published_at = now(), effective_from = now()
        WHERE id = $1`,
      [version],
    );
    await admin.query('COMMIT');
    return version;
  });
}

/** A person's id, as the API names them. Only in the database made for this run. */
export async function userId(email: string): Promise<string> {
  return asAdmin(async (admin) => {
    const { rows } = await admin.query<{ id: string }>('SELECT id FROM users WHERE email = $1', [
      email,
    ]);
    const id = rows[0]?.id;
    if (!id) throw new Error('No such person');
    return id;
  });
}

/**
 * Ends every platform role, as if nobody else were staff, so that a test of the
 * single-approver wait does not depend on what earlier tests left behind.
 */
export async function endAllStaffRoles(): Promise<void> {
  await asAdmin(async (admin) => {
    await admin.query('BEGIN');
    await pastTheOwnerRule(admin);
    await admin.query('DELETE FROM staff_roles');
    await admin.query('ALTER TABLE staff_roles ENABLE TRIGGER staff_keeps_an_owner');
    await admin.query('COMMIT');
  });
}

/**
 * The database keeps an active platform owner (D-193). These helpers set roles past
 * every rule, so they turn that check off for their own transaction only: the change is
 * undone with it, and each turns it on again before it commits.
 */
async function pastTheOwnerRule(admin: pg.Client): Promise<void> {
  await admin.query('ALTER TABLE staff_roles DISABLE TRIGGER staff_keeps_an_owner');
}

/**
 * Publishes terms for attendees that ask nobody to accept them, as staff would through
 * the console with a second person (D-325), so that the public pages have something to
 * show. Browsers that run together share the database: the first one adds it, and it
 * asks nothing of any account, so no other test sees a difference. Only in the
 * database made for this run of the tests.
 */
export async function publishAttendeeTerms(email: string): Promise<void> {
  await asAdmin(async (admin) => {
    await admin.query('BEGIN');
    const { rows } = await admin.query<{ id: string }>('SELECT id FROM users WHERE email = $1', [
      email,
    ]);
    const user = rows[0];
    if (!user) throw new Error('No such person');
    const added = await admin.query<{ id: string }>(
      `INSERT INTO legal_documents (id, reference, kind, audience, created_by, created_at,
                                    updated_by, updated_at)
       VALUES (gen_random_uuid(), 'e2e-attendee-terms', 'terms_of_service', 'attendees',
               $1, now(), $1, now())
       ON CONFLICT DO NOTHING RETURNING id`,
      [user.id],
    );
    const document = added.rows[0];
    if (document) {
      await admin.query(
        `INSERT INTO legal_document_versions (id, document_id, number, state, title, body,
             change_summary, acceptance, revision, review_statement, reviewed_revision,
             reviewed_by, reviewed_at, effective_from, published_by, published_at,
             created_by, created_at, updated_by, updated_at)
         VALUES (gen_random_uuid(), $1, 1, 'published', 'Terms for attendees', $3,
                 'First version', 'none', 1, 'Reviewed by Sample Name, counsel', 1,
                 $2, now(), now() - interval '1 minute', $2, now(), $2, now(), $2, now())`,
        [
          document.id,
          user.id,
          'These terms are for a browser test.\n\nThey ask nobody to accept them.',
        ],
      );
    }
    await admin.query('COMMIT');
  });
}

/**
 * A planned market for a country, with one currency, language and time zone, as staff
 * set one up, unless the country has one already. Only in the database made for this
 * run of the tests.
 */
export async function ensureMarket(
  country: string,
  currency: string,
  timezone: string,
  staff: string,
): Promise<void> {
  await asAdmin(async (admin) => {
    await admin.query('BEGIN');
    try {
      const by = await admin.query<{ id: string }>('SELECT id FROM users WHERE email = $1', [
        staff,
      ]);
      const person = by.rows[0]?.id;
      if (!person) throw new Error('No such person');
      await admin.query(
        `INSERT INTO currencies (id, code, created_by, created_at, updated_by, updated_at)
         VALUES (gen_random_uuid(), $1, $2, now(), $2, now()) ON CONFLICT (code) DO NOTHING`,
        [currency, person],
      );
      await admin.query(
        `INSERT INTO languages (id, tag, direction, translation, created_by, created_at,
                                updated_by, updated_at)
         VALUES (gen_random_uuid(), 'en', 'ltr', 'reviewed', $1, now(), $1, now())
         ON CONFLICT (tag) DO NOTHING`,
        [person],
      );
      const made = await admin.query<{ id: string }>(
        `INSERT INTO markets (id, country, default_currency, default_language, default_timezone,
                              calling_code, created_by, created_at, updated_by, updated_at)
         VALUES (gen_random_uuid(), $1, $2, 'en', $3, '+44', $4, now(), $4, now())
         ON CONFLICT (country) DO NOTHING RETURNING id`,
        [country, currency, timezone, person],
      );
      const market = made.rows[0]?.id;
      if (market) {
        await admin.query('INSERT INTO market_currencies (market_id, currency) VALUES ($1, $2)', [
          market,
          currency,
        ]);
        await admin.query("INSERT INTO market_languages (market_id, tag) VALUES ($1, 'en')", [
          market,
        ]);
        await admin.query('INSERT INTO market_timezones (market_id, zone) VALUES ($1, $2)', [
          market,
          timezone,
        ]);
      }
      await admin.query('COMMIT');
    } catch (failure) {
      await admin.query('ROLLBACK');
      throw failure;
    }
  });
}
