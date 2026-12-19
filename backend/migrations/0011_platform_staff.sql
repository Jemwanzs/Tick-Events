-- The people who run Tick'Events itself, kept apart from the workspaces (D-140).
--
-- The application reads these tables and cannot write to them. The first platform
-- owner is appointed by a command that uses the login for migrations, so nothing that
-- takes over the application can make itself staff.

-- The function from 0010 took whole rows. PostgreSQL then refuses some changes to those
-- tables, in newer versions of 17 also the ones below. These take plain values.
DROP FUNCTION member_name(memberships, users);

CREATE FUNCTION person_name(display_name text, first_name text, last_name text) RETURNS text
    LANGUAGE sql STABLE PARALLEL SAFE
    RETURN nullif(coalesce(display_name, concat_ws(' ', first_name, last_name)), '');

-- What a workspace calls someone. After they left: as it last knew them.
CREATE FUNCTION member_name(
    status text, former_name text, display_name text, first_name text, last_name text
) RETURNS text
    LANGUAGE sql STABLE PARALLEL SAFE
    RETURN CASE status WHEN 'ended' THEN former_name
                ELSE person_name(display_name, first_name, last_name) END;

-- Staff always have a confirmed address and two-step sign-in. Whoever turns the second
-- step off, in whatever way, meets this.
ALTER TABLE users
    ADD COLUMN is_staff boolean NOT NULL DEFAULT false,
    ADD CONSTRAINT users_staff_protected
        CHECK (NOT is_staff OR (has_second_step AND email_verified_at IS NOT NULL)),
    ADD CONSTRAINT users_id_is_staff_key UNIQUE (id, is_staff);

-- A staff account belongs to no workspace, and never did. The column is always false;
-- the key to users then holds from both sides, also when both change at once.
ALTER TABLE memberships
    ADD COLUMN is_staff boolean NOT NULL DEFAULT false CHECK (NOT is_staff),
    ADD CONSTRAINT memberships_not_staff_fkey
        FOREIGN KEY (user_id, is_staff) REFERENCES users (id, is_staff) ON DELETE RESTRICT;

-- What a role allows is in code, where tests check it.
CREATE TABLE staff_roles (
    user_id     uuid        NOT NULL,
    is_staff    boolean     NOT NULL DEFAULT true CHECK (is_staff),
    role        text        NOT NULL CHECK (role IN (
                                'platform_owner', 'super_administrator', 'operations_administrator',
                                'security_administrator', 'finance_administrator',
                                'support_administrator', 'compliance_administrator', 'platform_auditor')),
    created_at  timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, role),
    FOREIGN KEY (user_id, is_staff) REFERENCES users (id, is_staff) ON DELETE RESTRICT
);

-- What was done to the platform itself. Like audit_events, without a workspace.
CREATE TABLE platform_events (
    id             uuid        PRIMARY KEY,
    -- Nobody for what was done on the server, with the command.
    actor_user_id  uuid        REFERENCES users (id) ON DELETE RESTRICT,
    action         text        NOT NULL CHECK (action ~ '^[a-z_]+(\.[a-z_]+)+$' AND char_length(action) <= 100),
    target_kind    text        NOT NULL CHECK (target_kind ~ '^[a-z_]{1,50}$'),
    target_id      uuid        NOT NULL,
    reason         text        CHECK (char_length(reason) <= 1000),
    changes        jsonb       NOT NULL DEFAULT '{}' CHECK (jsonb_typeof(changes) = 'object'),
    request_id     uuid,
    occurred_at    timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX platform_events_occurred_at_idx ON platform_events (occurred_at DESC, id DESC);
CREATE INDEX platform_events_actor_user_id_idx ON platform_events (actor_user_id);

ALTER TABLE staff_roles     ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE platform_events ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY own_roles ON staff_roles FOR SELECT TO tickevents_app
    USING (user_id = current_user_id());

-- Both are needed: a transaction opened for staff work, and a person who has a role.
-- What staff do with their own account reaches no more than anyone's.
CREATE FUNCTION acting_as_staff() RETURNS boolean
    LANGUAGE sql STABLE PARALLEL SAFE
    RETURN coalesce(current_setting('app.staff', true), '') = 'on'
           AND EXISTS (SELECT 1 FROM staff_roles WHERE user_id = current_user_id());

CREATE POLICY staff_read ON platform_events FOR SELECT TO tickevents_app
    USING (acting_as_staff());

-- Staff see each other's names. Customers stay out of reach (D-217).
CREATE POLICY fellow_staff ON users FOR SELECT TO tickevents_app
    USING (is_staff AND acting_as_staff());

GRANT SELECT ON staff_roles, platform_events TO tickevents_app;

-- For the command, which runs with the login of the migrations. The policies bind it
-- like any other, so each thing it does is named here.
CREATE POLICY appointing ON staff_roles TO CURRENT_USER USING (true) WITH CHECK (true);
CREATE POLICY appointing ON platform_events FOR INSERT TO CURRENT_USER WITH CHECK (true);
CREATE POLICY appointing_find ON users FOR SELECT TO CURRENT_USER
    USING (lower(email) = lower(current_email()));
CREATE POLICY appointing ON users TO CURRENT_USER
    USING (id = current_user_id()) WITH CHECK (id = current_user_id());
CREATE POLICY appointing ON sessions TO CURRENT_USER
    USING (user_id = current_user_id());
CREATE POLICY appointing ON account_events FOR INSERT TO CURRENT_USER
    WITH CHECK (user_id = current_user_id());
CREATE POLICY appointing ON jobs FOR INSERT TO CURRENT_USER
    WITH CHECK (tenant_id IS NULL AND user_id = current_user_id());

-- Moving to a new phone. The app in use keeps working until the new one has given a
-- right code, so the account is never without a second step in between.
ALTER TABLE user_factors
    ADD COLUMN next_secret bytea CHECK (octet_length(next_secret) = 48),
    ADD COLUMN next_key_id text  CHECK (next_key_id ~ '^[0-9a-f]{16}$'),
    ADD CONSTRAINT user_factors_next_check CHECK ((next_secret IS NULL) = (next_key_id IS NULL));
GRANT UPDATE (next_secret, next_key_id) ON user_factors TO tickevents_app;
