-- Who did what, and how often something may be tried.

-- What happened inside a workspace. The application may add and read, never
-- change or remove. It cannot choose the time or the actor either: the time is
-- a default it has no right to set, and the policy ties the actor to the person
-- the transaction acts for. No person means the system itself.
CREATE TABLE audit_events (
    id             uuid        PRIMARY KEY,
    tenant_id      uuid        NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    actor_user_id  uuid        REFERENCES users (id) ON DELETE RESTRICT,
    action         text        NOT NULL CHECK (action ~ '^[a-z_]+(\.[a-z_]+)+$' AND char_length(action) <= 100),
    target_kind    text        NOT NULL CHECK (target_kind ~ '^[a-z_]{1,50}$'),
    target_id      uuid        NOT NULL,
    reason         text        CHECK (char_length(reason) <= 1000),
    changes        jsonb       NOT NULL DEFAULT '{}' CHECK (jsonb_typeof(changes) = 'object'),
    -- Finds the matching log lines. Absent for background work.
    request_id     uuid,
    occurred_at    timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX audit_events_tenant_id_occurred_at_idx ON audit_events (tenant_id, occurred_at DESC, id DESC);
CREATE INDEX audit_events_actor_user_id_idx ON audit_events (actor_user_id);

-- What happened to a person's own account, such as a sign-in. Belongs to no workspace.
CREATE TABLE account_events (
    id           uuid        PRIMARY KEY,
    user_id      uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    action       text        NOT NULL CHECK (action ~ '^[a-z_]+(\.[a-z_]+)+$' AND char_length(action) <= 100),
    changes      jsonb       NOT NULL DEFAULT '{}' CHECK (jsonb_typeof(changes) = 'object'),
    request_id   uuid,
    occurred_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX account_events_user_id_occurred_at_idx ON account_events (user_id, occurred_at DESC, id DESC);

ALTER TABLE audit_events   ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE account_events ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON audit_events FOR SELECT TO tickevents_app
    USING (tenant_id = current_tenant_id());

CREATE POLICY tenant_append ON audit_events FOR INSERT TO tickevents_app
    WITH CHECK (
        tenant_id = current_tenant_id()
        AND actor_user_id IS NOT DISTINCT FROM current_user_id()
    );

CREATE POLICY own_events ON account_events FOR SELECT TO tickevents_app
    USING (user_id = current_user_id());

CREATE POLICY own_append ON account_events FOR INSERT TO tickevents_app
    WITH CHECK (user_id = current_user_id());

-- occurred_at is left out on purpose.
GRANT SELECT,
      INSERT (id, tenant_id, actor_user_id, action, target_kind, target_id, reason, changes, request_id)
   ON audit_events TO tickevents_app;
GRANT SELECT, INSERT (id, user_id, action, changes, request_id)
   ON account_events TO tickevents_app;

-- Counts attempts. Not tenant data: subjects are keyed hashes, because a plain
-- hash of a network address can be reversed by trying them all.
CREATE TABLE rate_limits (
    scope          text        NOT NULL CHECK (scope ~ '^[a-z_.]{1,50}$'),
    subject        bytea       NOT NULL CHECK (octet_length(subject) = 32),
    attempts       integer     NOT NULL CHECK (attempts > 0),
    blocked_until  timestamptz,
    expires_at     timestamptz NOT NULL,
    PRIMARY KEY (scope, subject)
);
GRANT SELECT, INSERT, UPDATE, DELETE ON rate_limits TO tickevents_app;
