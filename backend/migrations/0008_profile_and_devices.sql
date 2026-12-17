-- A person's details and preferences, changing an address, and known devices.

-- One name is enough: not everyone has two (D-137).
ALTER TABLE users RENAME COLUMN name TO first_name;
ALTER TABLE users
    ADD COLUMN last_name     text CHECK (last_name ~ '\S' AND char_length(last_name) <= 200),
    ADD COLUMN display_name  text CHECK (display_name ~ '\S' AND char_length(display_name) <= 200),
    -- Nothing chosen means: decide from the browser.
    ADD COLUMN language      text CHECK (language ~ '^[a-z]{2,3}(-[A-Za-z0-9]{2,8})*$' AND char_length(language) <= 35),
    ADD COLUMN time_zone     text CHECK (time_zone ~ '\S' AND char_length(time_zone) <= 64),
    ADD COLUMN country       text CHECK (country ~ '^[A-Z]{2}$');

-- A change of address waits here until its link is opened. Both addresses stay for
-- a while, because the old one is told too. The worker removes the row.
CREATE TABLE email_changes (
    id            uuid        PRIMARY KEY,
    user_id       uuid        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    old_email     text        NOT NULL CHECK (char_length(old_email) BETWEEN 3 AND 254),
    new_email     text        NOT NULL CHECK (char_length(new_email) BETWEEN 3 AND 254),
    created_at    timestamptz NOT NULL,
    confirmed_at  timestamptz,
    UNIQUE (user_id, id)
);

ALTER TABLE email_tokens DROP CONSTRAINT email_tokens_purpose_check;
ALTER TABLE email_tokens
    ADD CONSTRAINT email_tokens_purpose_check
        CHECK (purpose IN ('verify_email', 'reset_password', 'change_email')),
    ADD COLUMN email_change_id uuid,
    ADD CONSTRAINT email_tokens_change_check
        CHECK ((purpose = 'change_email') = (email_change_id IS NOT NULL)),
    ADD FOREIGN KEY (user_id, email_change_id) REFERENCES email_changes (user_id, id) ON DELETE CASCADE;
CREATE INDEX email_tokens_email_change_id_idx ON email_tokens (user_id, email_change_id);

-- A browser is known by a random value in its own cookie, and by nothing about the
-- device itself (D-144).
CREATE TABLE devices (
    id            uuid        PRIMARY KEY,
    user_id       uuid        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    secret_hash   bytea       NOT NULL CHECK (octet_length(secret_hash) = 32),
    -- Given by the person.
    name          text        CHECK (name ~ '\S' AND char_length(name) <= 60),
    browser       text        CHECK (browser ~ '^[A-Za-z ]{1,30}$'),
    system        text        CHECK (system ~ '^[A-Za-z ]{1,30}$'),
    created_at    timestamptz NOT NULL,
    last_used_at  timestamptz NOT NULL,
    -- Two people may share a browser. Each has their own row for it.
    UNIQUE (user_id, secret_hash),
    UNIQUE (user_id, id)
);

ALTER TABLE sessions
    -- Sessions from before this change have none.
    ADD COLUMN device_id uuid,
    -- Whether the browser keeps the cookie when it closes (D-143).
    ADD COLUMN persistent boolean NOT NULL DEFAULT false,
    ADD FOREIGN KEY (user_id, device_id) REFERENCES devices (user_id, id) ON DELETE CASCADE;
ALTER TABLE sessions ALTER COLUMN persistent DROP DEFAULT;
CREATE INDEX sessions_device_id_idx ON sessions (user_id, device_id);

-- So that people recognise their own sign-ins, and see those that are not theirs.
ALTER TABLE account_events
    ADD COLUMN browser text CHECK (browser ~ '^[A-Za-z ]{1,30}$'),
    ADD COLUMN system  text CHECK (system ~ '^[A-Za-z ]{1,30}$');

ALTER TABLE email_changes ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE devices       ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY own_rows ON email_changes TO tickevents_app
    USING (user_id = current_user_id())
    WITH CHECK (user_id = current_user_id());
CREATE POLICY own_rows ON devices TO tickevents_app
    USING (user_id = current_user_id())
    WITH CHECK (user_id = current_user_id());

CREATE POLICY cleaning_read ON email_changes FOR SELECT TO tickevents_app USING (is_worker());
CREATE POLICY cleaning ON email_changes FOR DELETE TO tickevents_app USING (is_worker());
CREATE POLICY cleaning_read ON devices FOR SELECT TO tickevents_app USING (is_worker());
CREATE POLICY cleaning ON devices FOR DELETE TO tickevents_app USING (is_worker());

GRANT INSERT (last_name),
      UPDATE (email, last_name, display_name, language, time_zone, country)
   ON users TO tickevents_app;
GRANT INSERT (email_change_id) ON email_tokens TO tickevents_app;
GRANT SELECT, DELETE,
      INSERT (id, user_id, old_email, new_email, created_at),
      UPDATE (confirmed_at)
   ON email_changes TO tickevents_app;
GRANT SELECT, INSERT, DELETE, UPDATE (name, browser, system, last_used_at)
   ON devices TO tickevents_app;
GRANT INSERT (browser, system) ON account_events TO tickevents_app;
