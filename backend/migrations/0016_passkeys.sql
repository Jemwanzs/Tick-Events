-- Passkeys (D-289, D-197): signing in with a key that never leaves the person's
-- device, unlocked there by its PIN, fingerprint or face.

-- A person's passkeys. Only the public half is here; the device keeps the rest.
CREATE TABLE passkeys (
    id             uuid        PRIMARY KEY,
    user_id        uuid        NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    -- Chosen by the device. One device's key belongs to one account only.
    credential_id  bytea       NOT NULL UNIQUE
                               CHECK (octet_length(credential_id) BETWEEN 16 AND 1023),
    -- The public key, its algorithm and its counter, as the passkey library keeps them.
    -- Nothing in it opens anything without the device.
    credential     jsonb       NOT NULL CHECK (octet_length(credential::text) <= 16384),
    -- Given by the person.
    name           text        NOT NULL CHECK (name ~ '\S' AND char_length(name) <= 60),
    created_at     timestamptz NOT NULL,
    last_used_at   timestamptz
);
CREATE INDEX passkeys_user_id_idx ON passkeys (user_id);

-- A sign-in, a new passkey or a confirmation that has begun and not ended yet. Each
-- is used once and lasts minutes. The browser holds a random value for it, of
-- which only the hash is here, and the transaction names that hash to see the row.
CREATE TABLE passkey_challenges (
    secret_hash  bytea       PRIMARY KEY CHECK (octet_length(secret_hash) = 32),
    purpose      text        NOT NULL CHECK (purpose IN ('sign_in', 'add', 'confirm')),
    -- A sign-in belongs to nobody yet. The others belong to the session that began them.
    user_id      uuid        REFERENCES users (id) ON DELETE CASCADE,
    session_id   uuid        REFERENCES sessions (id) ON DELETE CASCADE,
    -- The challenge sent to the device, and what the library needs to check the answer.
    state        jsonb       NOT NULL CHECK (octet_length(state::text) <= 65536),
    expires_at   timestamptz NOT NULL,
    CHECK ((purpose = 'sign_in') = (user_id IS NULL)),
    CHECK ((user_id IS NULL) = (session_id IS NULL))
);
CREATE INDEX passkey_challenges_expires_at_idx ON passkey_challenges (expires_at);

ALTER TABLE passkeys           ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE passkey_challenges ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY own_rows ON passkeys TO tickevents_app
    USING (user_id = current_user_id())
    WITH CHECK (user_id = current_user_id());

-- Whoever holds a ceremony's value sees it, and uses it up. It is begun under that
-- value, for nobody yet or for the person signed in.
CREATE POLICY by_secret ON passkey_challenges FOR SELECT TO tickevents_app
    USING (secret_hash = current_secret());
CREATE POLICY used_up ON passkey_challenges FOR DELETE TO tickevents_app
    USING (secret_hash = current_secret());
CREATE POLICY begun ON passkey_challenges FOR INSERT TO tickevents_app
    WITH CHECK (secret_hash = current_secret()
                AND (user_id IS NULL OR user_id = current_user_id()));

-- The worker clears what has expired.
CREATE POLICY cleaning_read ON passkey_challenges FOR SELECT TO tickevents_app
    USING (is_worker());
CREATE POLICY cleaning ON passkey_challenges FOR DELETE TO tickevents_app
    USING (is_worker());

GRANT SELECT, DELETE,
      INSERT (id, user_id, credential_id, credential, name, created_at),
      UPDATE (credential, name, last_used_at)
   ON passkeys TO tickevents_app;
GRANT SELECT, DELETE,
      INSERT (secret_hash, purpose, user_id, session_id, state, expires_at)
   ON passkey_challenges TO tickevents_app;
