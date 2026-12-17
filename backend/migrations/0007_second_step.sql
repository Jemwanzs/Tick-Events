-- Two-step sign-in, and confirming identity again before a sensitive change.

-- The authenticator app of a person. It counts once enabled_at is set; before
-- that, its owner has not shown that the app gives the right codes.
CREATE TABLE user_factors (
    user_id     uuid        PRIMARY KEY REFERENCES users (id) ON DELETE CASCADE,
    -- Encrypted by the application, for this person only. The key is not here.
    secret      bytea       NOT NULL CHECK (octet_length(secret) = 48),
    -- Says which key, so that keys can be replaced.
    key_id      text        NOT NULL CHECK (key_id ~ '^[0-9a-f]{16}$'),
    -- The 30 seconds of the newest code used. Older codes, and this one, are refused.
    last_step   bigint      NOT NULL DEFAULT 0,
    enabled_at  timestamptz,
    created_at  timestamptz NOT NULL DEFAULT now()
);

-- For a lost phone. Deleted when used.
CREATE TABLE recovery_codes (
    user_id    uuid   NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    -- SHA-256. A code has 80 random bits, too many to try.
    code_hash  bytea  NOT NULL CHECK (octet_length(code_hash) = 32),
    PRIMARY KEY (user_id, code_hash)
);

ALTER TABLE user_factors   ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE recovery_codes ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY own_rows ON user_factors TO tickevents_app
    USING (user_id = current_user_id())
    WITH CHECK (user_id = current_user_id());

CREATE POLICY own_rows ON recovery_codes TO tickevents_app
    USING (user_id = current_user_id())
    WITH CHECK (user_id = current_user_id());

GRANT SELECT, DELETE,
      INSERT (user_id, secret, key_id),
      UPDATE (secret, key_id, last_step, enabled_at)
   ON user_factors TO tickevents_app;
GRANT SELECT, INSERT, DELETE ON recovery_codes TO tickevents_app;

-- When the person last gave their password, and their code if they use one.
-- Sessions from before this change count as never confirmed.
ALTER TABLE sessions ADD COLUMN confirmed_at timestamptz NOT NULL DEFAULT 'epoch';
ALTER TABLE sessions ALTER COLUMN confirmed_at DROP DEFAULT;
GRANT UPDATE (secret_hash, confirmed_at) ON sessions TO tickevents_app;
