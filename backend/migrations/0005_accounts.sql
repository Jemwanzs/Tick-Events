-- Passwords, sessions and links sent by email.
--
-- Nobody is signed in yet when someone signs in, opens a link or makes a request.
-- The transaction then names the one thing it was given, and sees only the row
-- that matches:
--   app.email   an address typed into a form
--   app.secret  the hash of a session value or of a link's token, in hex
-- All of it ends with the transaction, like the settings in 0002.

CREATE FUNCTION current_email() RETURNS text
    LANGUAGE sql STABLE PARALLEL SAFE
    RETURN nullif(current_setting('app.email', true), '');

CREATE FUNCTION current_secret() RETURNS bytea
    LANGUAGE sql STABLE PARALLEL SAFE
    RETURN decode(nullif(current_setting('app.secret', true), ''), 'hex');

-- Apart from users, so that reading a person can never bring the hash along.
CREATE TABLE user_passwords (
    user_id     uuid        PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    -- Argon2id, with its settings and salt.
    hash        text        NOT NULL CHECK (hash LIKE '$argon2id$%' AND char_length(hash) <= 200),
    updated_at  timestamptz NOT NULL DEFAULT now()
);

-- An ended session is deleted; account_events keeps the record of it.
CREATE TABLE sessions (
    id            uuid        PRIMARY KEY,
    user_id       uuid        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    -- SHA-256 of the cookie's random value, which is kept nowhere.
    secret_hash   bytea       NOT NULL UNIQUE CHECK (octet_length(secret_hash) = 32),
    -- Names such as Firefox and Android, so that a person can tell devices apart.
    browser       text        CHECK (browser ~ '^[A-Za-z ]{1,30}$'),
    system        text        CHECK (system ~ '^[A-Za-z ]{1,30}$'),
    created_at    timestamptz NOT NULL,
    last_used_at  timestamptz NOT NULL,
    expires_at    timestamptz NOT NULL CHECK (expires_at > created_at)
);
CREATE INDEX sessions_user_id_idx ON sessions (user_id);

-- Deleted when used.
CREATE TABLE email_tokens (
    id           uuid        PRIMARY KEY,
    user_id      uuid        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    purpose      text        NOT NULL CHECK (purpose IN ('verify_email', 'reset_password')),
    secret_hash  bytea       NOT NULL UNIQUE CHECK (octet_length(secret_hash) = 32),
    expires_at   timestamptz NOT NULL,
    created_at   timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX email_tokens_user_id_idx ON email_tokens (user_id);

ALTER TABLE user_passwords ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE sessions       ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE email_tokens   ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY own_rows ON user_passwords TO tickevents_app
    USING (user_id = current_user_id())
    WITH CHECK (user_id = current_user_id());

CREATE POLICY own_rows ON sessions TO tickevents_app
    USING (user_id = current_user_id())
    WITH CHECK (user_id = current_user_id());

CREATE POLICY own_rows ON email_tokens TO tickevents_app
    USING (user_id = current_user_id())
    WITH CHECK (user_id = current_user_id());

-- Only to find out whose row it is. The work itself then runs as that person.
CREATE POLICY by_email ON users FOR SELECT TO tickevents_app
    USING (lower(email) = lower(current_email()));

CREATE POLICY by_secret ON sessions FOR SELECT TO tickevents_app
    USING (secret_hash = current_secret());

CREATE POLICY by_secret ON email_tokens FOR SELECT TO tickevents_app
    USING (secret_hash = current_secret());

-- The worker clears what has expired.
CREATE POLICY cleaning_read ON sessions FOR SELECT TO tickevents_app USING (is_worker());
CREATE POLICY cleaning ON sessions FOR DELETE TO tickevents_app USING (is_worker());
CREATE POLICY cleaning_read ON email_tokens FOR SELECT TO tickevents_app USING (is_worker());
CREATE POLICY cleaning ON email_tokens FOR DELETE TO tickevents_app USING (is_worker());

-- An address cannot be changed yet, and nobody can be deleted.
GRANT INSERT (id, name, email), UPDATE (name, email_verified_at, updated_at)
   ON users TO tickevents_app;
GRANT SELECT, INSERT, UPDATE (hash, updated_at) ON user_passwords TO tickevents_app;
GRANT SELECT, INSERT, DELETE, UPDATE (last_used_at) ON sessions TO tickevents_app;
GRANT SELECT, DELETE, INSERT (id, user_id, purpose, secret_hash, expires_at)
   ON email_tokens TO tickevents_app;
