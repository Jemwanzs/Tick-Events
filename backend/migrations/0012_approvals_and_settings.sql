-- Platform settings, and requests that a second person approves (P04-M2, ADR 0008).
--
-- Both belong to the platform and carry no tenant_id. Staff reach them only inside a
-- staff transaction (acting_as_staff). What each setting means, its limits and which
-- way loosens it are in code, where tests check them.

-- One row per setting, made here with the value that applied before, so that the
-- default lives in one place. No secret is ever kept here: integration credentials get
-- a table of their own that no list reads (P04-M4).
CREATE TABLE platform_settings (
    id          uuid        PRIMARY KEY DEFAULT gen_random_uuid(),
    key         text        NOT NULL UNIQUE CHECK (key ~ '^[a-z_]+(\.[a-z_]+)+$' AND char_length(key) <= 100),
    value       jsonb       NOT NULL,
    -- Raised by each change, so that two people editing at once cannot overwrite each other.
    version     integer     NOT NULL DEFAULT 1 CHECK (version > 0),
    -- Nobody for the value set here.
    updated_by  uuid        REFERENCES users (id) ON DELETE RESTRICT,
    updated_at  timestamptz NOT NULL DEFAULT now()
);

INSERT INTO platform_settings (key, value) VALUES
    -- D-130: staff are signed out after this long without use, and after this long at most.
    ('security.staff_idle_minutes', '30'),
    ('security.staff_session_hours', '12'),
    -- How long a request may wait for a decision and then for being carried out.
    ('approvals.request_days', '7'),
    -- D-148: with nobody else who may approve, the person who asked waits this long.
    ('approvals.single_approver_hours', '24');

ALTER TABLE platform_settings ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

-- Every session check reads the limits for staff, so anyone may read the settings.
-- None of them is personal or secret.
CREATE POLICY anyone_reads ON platform_settings FOR SELECT TO tickevents_app USING (true);
CREATE POLICY staff_change ON platform_settings FOR UPDATE TO tickevents_app
    USING (acting_as_staff())
    WITH CHECK (acting_as_staff() AND updated_by = current_user_id());

GRANT SELECT, UPDATE (value, version, updated_by, updated_at) ON platform_settings TO tickevents_app;

-- A sensitive change, described before it is made (ADR 0008).
CREATE TABLE approval_requests (
    id                uuid        PRIMARY KEY,
    -- Such as setting.change. What each kind may change is in code.
    kind              text        NOT NULL CHECK (kind ~ '^[a-z_]+(\.[a-z_]+)+$' AND char_length(kind) <= 100),
    target_kind       text        NOT NULL CHECK (target_kind ~ '^[a-z_]{1,50}$'),
    target_id         uuid        NOT NULL,
    -- The change, with the value it replaces, so that a changed target stops it.
    change            jsonb       NOT NULL CHECK (jsonb_typeof(change) = 'object'),
    reason            text        NOT NULL CHECK (char_length(btrim(reason)) BETWEEN 1 AND 1000),
    requested_by      uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    status            text        NOT NULL DEFAULT 'pending' CHECK (status IN (
                                      'pending', 'returned', 'approved', 'rejected',
                                      'cancelled', 'expired', 'carried_out', 'failed')),
    decided_by        uuid        REFERENCES users (id) ON DELETE RESTRICT,
    decided_at        timestamptz,
    -- D-148: the person who asked approved it, because nobody else could.
    no_second_person  boolean     NOT NULL DEFAULT false,
    -- Before this, the person who asked may not approve it themselves.
    wait_until        timestamptz NOT NULL,
    expires_at        timestamptz NOT NULL,
    created_at        timestamptz NOT NULL DEFAULT now(),
    updated_at        timestamptz NOT NULL DEFAULT now(),
    request_id        uuid,
    -- Nobody approves their own request, unless the record says that nobody else could.
    CONSTRAINT approval_requests_second_person
        CHECK (decided_by IS DISTINCT FROM requested_by OR no_second_person),
    CONSTRAINT approval_requests_decided
        CHECK ((decided_by IS NULL) = (decided_at IS NULL)),
    CONSTRAINT approval_requests_approved_by_someone
        CHECK (status NOT IN ('approved', 'carried_out', 'failed') OR decided_by IS NOT NULL),
    CONSTRAINT approval_requests_wait
        CHECK (wait_until <= expires_at)
);
-- One open request for one thing at a time, so that two cannot contradict each other.
CREATE UNIQUE INDEX approval_requests_open_target_key ON approval_requests (target_kind, target_id)
    WHERE status IN ('pending', 'returned', 'approved');
CREATE INDEX approval_requests_created_at_idx ON approval_requests (created_at DESC, id DESC);

-- Each step of a request, in order. Never changed.
CREATE TABLE approval_actions (
    id           uuid        PRIMARY KEY,
    request_id   uuid        NOT NULL REFERENCES approval_requests (id) ON DELETE RESTRICT,
    -- Nobody when the request ran out of time.
    actor_user_id uuid       REFERENCES users (id) ON DELETE RESTRICT,
    action       text        NOT NULL CHECK (action IN (
                                 'requested', 'approved', 'rejected', 'returned', 'resubmitted',
                                 'cancelled', 'expired', 'carried_out', 'failed')),
    note         text        CHECK (char_length(note) <= 1000),
    occurred_at  timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX approval_actions_request_id_idx ON approval_actions (request_id, occurred_at, id);

ALTER TABLE approval_requests ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE approval_actions  ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY staff_read ON approval_requests FOR SELECT TO tickevents_app USING (acting_as_staff());
CREATE POLICY staff_ask ON approval_requests FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND requested_by = current_user_id() AND status = 'pending'
                AND decided_by IS NULL);
CREATE POLICY staff_decide ON approval_requests FOR UPDATE TO tickevents_app
    USING (acting_as_staff()) WITH CHECK (acting_as_staff());

CREATE POLICY staff_read ON approval_actions FOR SELECT TO tickevents_app USING (acting_as_staff());
-- A step names whoever took it. Running out of time names nobody.
CREATE POLICY staff_act ON approval_actions FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff()
                AND (actor_user_id = current_user_id() OR (actor_user_id IS NULL AND action = 'expired')));

GRANT SELECT,
      INSERT (id, kind, target_kind, target_id, change, reason, requested_by, wait_until,
              expires_at, created_at, updated_at, request_id),
      UPDATE (change, reason, status, decided_by, decided_at, no_second_person, wait_until, expires_at,
              updated_at)
   ON approval_requests TO tickevents_app;
GRANT SELECT, INSERT ON approval_actions TO tickevents_app;

-- The console now adds its own records to platform history, under the name of whoever
-- acts. It still cannot change or remove one.
CREATE POLICY staff_record ON platform_events FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND actor_user_id = current_user_id());
GRANT INSERT ON platform_events TO tickevents_app;
CREATE INDEX platform_events_target_idx ON platform_events (target_kind, target_id, occurred_at DESC);


-- Who holds which role, for staff only. Whether anyone else may approve a request
-- depends on it (D-148). A policy on staff_roles cannot ask whether the reader is staff
-- without asking itself, so this runs as the owner of the table, whose policy from 0011
-- lets it read every role, and answers only inside a staff transaction.
CREATE FUNCTION staff_role_holders() RETURNS TABLE (user_id uuid, role text)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT r.user_id, r.role FROM staff_roles r
         WHERE acting_as_staff()
         ORDER BY r.user_id, r.role;
    END;
REVOKE ALL ON FUNCTION staff_role_holders() FROM PUBLIC;
GRANT EXECUTE ON FUNCTION staff_role_holders() TO tickevents_app;
