-- Work to do after a change, saved in the same transaction as the change.
--
-- A job keeps the person and workspace it was asked for, and runs with exactly
-- those. The rest of the application can add jobs and cannot see them: only the
-- queue itself, which sets app.worker, reads or changes them.

CREATE FUNCTION is_worker() RETURNS boolean
    LANGUAGE sql STABLE PARALLEL SAFE
    RETURN coalesce(current_setting('app.worker', true), '') = 'on';

CREATE TABLE jobs (
    id          uuid        PRIMARY KEY,
    kind        text        NOT NULL CHECK (kind ~ '^[a-z_]+(\.[a-z_]+)+$' AND char_length(kind) <= 100),
    tenant_id   uuid        REFERENCES tenants (id) ON DELETE RESTRICT,
    user_id     uuid        REFERENCES users (id) ON DELETE RESTRICT,
    -- References only. Never a secret, an address or the text of a message.
    payload     jsonb       NOT NULL DEFAULT '{}' CHECK (jsonb_typeof(payload) = 'object'),
    -- When it may run. While it runs, when another worker may take it over.
    run_at      timestamptz NOT NULL,
    attempts    integer     NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    -- A short code, because the text of an error can repeat personal data.
    last_error  text        CHECK (last_error ~ '^[a-z0-9_]{1,50}$'),
    -- Set when nobody will try again. The row stays until someone deals with it.
    failed_at   timestamptz,
    -- Finds the log lines of the request that asked for it.
    request_id  uuid,
    created_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX jobs_run_at_idx ON jobs (run_at) WHERE failed_at IS NULL;

ALTER TABLE jobs ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY own_context ON jobs FOR INSERT TO tickevents_app
    WITH CHECK (
        tenant_id IS NOT DISTINCT FROM current_tenant_id()
        AND user_id IS NOT DISTINCT FROM current_user_id()
    );

CREATE POLICY queue_read ON jobs FOR SELECT TO tickevents_app USING (is_worker());
CREATE POLICY queue_update ON jobs FOR UPDATE TO tickevents_app USING (is_worker());
CREATE POLICY queue_delete ON jobs FOR DELETE TO tickevents_app USING (is_worker());

GRANT SELECT, DELETE,
      INSERT (id, kind, tenant_id, user_id, payload, run_at, request_id),
      UPDATE (run_at, attempts, last_error, failed_at)
   ON jobs TO tickevents_app;
