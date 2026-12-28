-- The integration registry and its protected credentials (P04-M4 part 2, D-296).
--
-- The platform's own providers, with no tenant_id: organizers' own arrive with
-- payments (P09), each with its tenant_id. Registering a provider connects nothing.
-- No adapter exists yet, so nothing reads a credential back, and the application login
-- cannot: it may write a sealed value and erase it, never select it. Whoever adds the
-- first adapter grants that read on purpose.

CREATE TABLE integrations (
    id           uuid        PRIMARY KEY,
    -- The provider's name as staff write it, such as Paystack.
    provider     text        NOT NULL CHECK (char_length(provider) BETWEEN 1 AND 80),
    -- What it does for Tick'Events. The groups of P005 §24 are in code.
    category     text        NOT NULL CHECK (category IN (
                                 'payments', 'email', 'sms', 'whatsapp', 'push', 'storage',
                                 'monitoring', 'error_tracking', 'analytics', 'cdn',
                                 'security')),
    -- Sandbox and production are separate entries, with separate credentials.
    environment  text        NOT NULL CHECK (environment IN ('sandbox', 'production')),
    -- Turned off by staff. Whether it is configured depends on its credentials.
    disabled     boolean     NOT NULL DEFAULT false,
    -- Where and in what the provider works, by its own account: ISO 3166-1 alpha-2 and
    -- ISO 4217 codes, checked in code. Not a promise that Tick'Events works there.
    markets      text[]      NOT NULL DEFAULT '{}' CHECK (cardinality(markets) <= 250),
    currencies   text[]      NOT NULL DEFAULT '{}' CHECK (cardinality(currencies) <= 200),
    note         text        CHECK (char_length(note) <= 1000),
    -- The configuration version: raised by every change, credentials included.
    version      integer     NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by   uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at   timestamptz NOT NULL,
    updated_by   uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    updated_at   timestamptz NOT NULL
);

CREATE UNIQUE INDEX integrations_provider_key
    ON integrations (lower(provider), category, environment);

-- Credentials, apart from the register, so that no list reads them. A value is kept
-- sealed (encrypted with a key outside the database, bound to its row) only while it
-- waits for a second person or is in use; afterwards it is erased and only the names
-- of its fields stay.
CREATE TABLE integration_credentials (
    id              uuid        PRIMARY KEY,
    integration_id  uuid        NOT NULL REFERENCES integrations (id) ON DELETE RESTRICT,
    state           text        NOT NULL DEFAULT 'pending' CHECK (state IN (
                                    'pending', 'active', 'replaced', 'revoked', 'withdrawn')),
    -- The names of the values it holds, such as secretKey. Never the values.
    fields          text[]      NOT NULL CHECK (cardinality(fields) BETWEEN 1 AND 10),
    key_id          text        CHECK (key_id ~ '^[0-9a-f]{16}$'),
    sealed          bytea,
    created_by      uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at      timestamptz NOT NULL,
    activated_at    timestamptz,
    ended_by        uuid        REFERENCES users (id) ON DELETE RESTRICT,
    ended_at        timestamptz,
    CONSTRAINT integration_credentials_sealed_while_usable
        CHECK ((state IN ('pending', 'active')) = (sealed IS NOT NULL AND key_id IS NOT NULL)),
    CONSTRAINT integration_credentials_active_since
        CHECK ((state = 'pending') = (activated_at IS NULL) OR state = 'withdrawn')
);

-- One set in use, and one waiting, per integration.
CREATE UNIQUE INDEX integration_credentials_one_active
    ON integration_credentials (integration_id) WHERE state = 'active';
CREATE UNIQUE INDEX integration_credentials_one_pending
    ON integration_credentials (integration_id) WHERE state = 'pending';

-- A value that waited for a request that ended without being carried out is erased
-- with it, however the request ended: refused, taken back, run out of time or failed.
CREATE FUNCTION withdraw_waiting_credential() RETURNS trigger
    LANGUAGE plpgsql SET search_path = pg_catalog, public
AS $$
BEGIN
    UPDATE integration_credentials
       SET state = 'withdrawn', sealed = NULL, key_id = NULL, ended_at = NEW.updated_at
     WHERE integration_id = NEW.target_id AND state = 'pending';
    RETURN NULL;
END
$$;

CREATE TRIGGER approval_requests_withdraw_credential
    AFTER UPDATE OF status ON approval_requests
    FOR EACH ROW
    WHEN (NEW.kind = 'integration.credentials'
          AND OLD.status IN ('pending', 'returned', 'approved')
          AND NEW.status IN ('rejected', 'cancelled', 'expired', 'failed'))
    EXECUTE FUNCTION withdraw_waiting_credential();

ALTER TABLE integrations            ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE integration_credentials ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY staff_read ON integrations FOR SELECT TO tickevents_app USING (acting_as_staff());
CREATE POLICY staff_add ON integrations FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND created_by = current_user_id() AND updated_by = current_user_id());
CREATE POLICY staff_change ON integrations FOR UPDATE TO tickevents_app
    USING (acting_as_staff()) WITH CHECK (acting_as_staff() AND updated_by = current_user_id());

CREATE POLICY staff_read ON integration_credentials FOR SELECT TO tickevents_app
    USING (acting_as_staff());
CREATE POLICY staff_add ON integration_credentials FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND created_by = current_user_id() AND state = 'pending');
CREATE POLICY staff_change ON integration_credentials FOR UPDATE TO tickevents_app
    USING (acting_as_staff()) WITH CHECK (acting_as_staff());

GRANT SELECT,
      INSERT (id, provider, category, environment, markets, currencies, note, created_by,
              created_at, updated_by, updated_at),
      UPDATE (disabled, markets, currencies, note, version, updated_by, updated_at)
   ON integrations TO tickevents_app;
-- Not key_id or sealed: the application writes and erases a value, and never reads one.
GRANT SELECT (id, integration_id, state, fields, created_by, created_at, activated_at, ended_by,
              ended_at),
      INSERT (id, integration_id, fields, key_id, sealed, created_by, created_at),
      UPDATE (state, key_id, sealed, activated_at, ended_by, ended_at)
   ON integration_credentials TO tickevents_app;
