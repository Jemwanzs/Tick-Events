-- Verification cases and the review queue (P04-M6 part 3b, D-328, P005 §11).
--
-- A case is one workspace's verification: the circumstances it was opened with (an
-- organizer type, a country, a plan and whether the organizer sells tickets), the
-- requirements that applied then, which never change (D-327), its status, its reviewer
-- and a history of steps that is only ever added to. Cases belong to a workspace, so
-- they carry tenant_id. The workspace may read its own (P05-M4 shows decisions to the
-- organizer); staff reach them only through the console_* functions below, which answer
-- only in a staff transaction (ADR 0010). Which step may follow which is decided by the
-- staff service; the functions apply a step only to the status and version it was
-- decided on, so two reviewers never both move a case.
--
-- Platform verification is not provider KYC or KYB, and never regulatory approval.
-- Organizers send documents from Phase 05; until then a reviewer records what was
-- received and how.

CREATE TABLE verification_cases (
    id                uuid        PRIMARY KEY,
    tenant_id         uuid        NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    -- How staff refer to it, shown as V-12.
    number            bigint      GENERATED ALWAYS AS IDENTITY UNIQUE,
    organizer_type_id uuid        NOT NULL REFERENCES organizer_types (id) ON DELETE RESTRICT,
    country           text        NOT NULL REFERENCES markets (country) ON DELETE RESTRICT,
    plan_reference    text        REFERENCES plans (reference) ON DELETE RESTRICT,
    sells_tickets     boolean     NOT NULL,
    -- The statuses of P005 §11. Expired is not stored: a verified case whose expiry has
    -- passed is expired. The words are in code.
    status            text        NOT NULL CHECK (status IN (
                                      'not_required', 'not_submitted', 'pending_review',
                                      'under_review', 'information_required', 'verified',
                                      'rejected')),
    -- The member of staff reviewing it, if anyone.
    assigned_to       uuid        REFERENCES users (id) ON DELETE RESTRICT,
    -- When what was asked first arrived.
    submitted_at      timestamptz,
    decided_by        uuid        REFERENCES users (id) ON DELETE RESTRICT,
    decided_at        timestamptz,
    -- For a verified case, when the verification stops counting, if ever.
    expires_at        timestamptz,
    version           integer     NOT NULL DEFAULT 1 CHECK (version > 0),
    opened_by         uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    opened_at         timestamptz NOT NULL,
    updated_at        timestamptz NOT NULL,
    CONSTRAINT verification_cases_decided CHECK (
        (status IN ('verified', 'rejected')) = (decided_at IS NOT NULL)
        AND (decided_at IS NULL) = (decided_by IS NULL)),
    CONSTRAINT verification_cases_expiry CHECK (expires_at IS NULL OR status = 'verified'),
    -- So that what belongs to a case names the case's own workspace.
    UNIQUE (id, tenant_id)
);

CREATE INDEX verification_cases_tenant ON verification_cases (tenant_id);
-- One open case per workspace at a time.
CREATE UNIQUE INDEX verification_cases_one_open ON verification_cases (tenant_id)
    WHERE status IN ('not_submitted', 'pending_review', 'under_review', 'information_required');

-- What the case asks for: the requirements that applied when it was opened.
CREATE TABLE verification_case_requirements (
    case_id        uuid NOT NULL,
    tenant_id      uuid NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    requirement_id uuid NOT NULL REFERENCES verification_requirements (id) ON DELETE RESTRICT,
    PRIMARY KEY (case_id, requirement_id),
    FOREIGN KEY (case_id, tenant_id) REFERENCES verification_cases (id, tenant_id)
        ON DELETE RESTRICT
);

CREATE INDEX verification_case_requirements_tenant
    ON verification_case_requirements (tenant_id);

-- The review history, only ever added to. Reasons and evidence are what a reviewer
-- typed: never a document, a secret or a payment detail.
CREATE TABLE verification_case_steps (
    id          uuid        PRIMARY KEY,
    case_id     uuid        NOT NULL,
    tenant_id   uuid        NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    action      text        NOT NULL CHECK (action IN (
                                'opened', 'received', 'assigned', 'review_started',
                                'information_requested', 'verified', 'rejected')),
    from_status text,
    to_status   text        NOT NULL,
    assigned_to uuid        REFERENCES users (id) ON DELETE RESTRICT,
    reason      text        CHECK (char_length(reason) BETWEEN 1 AND 1000),
    evidence    text        CHECK (char_length(evidence) BETWEEN 1 AND 2000),
    expires_at  timestamptz,
    taken_by    uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    taken_at    timestamptz NOT NULL,
    FOREIGN KEY (case_id, tenant_id) REFERENCES verification_cases (id, tenant_id)
        ON DELETE RESTRICT
);

CREATE INDEX verification_case_steps_case ON verification_case_steps (case_id, taken_at);
CREATE INDEX verification_case_steps_tenant ON verification_case_steps (tenant_id);

ALTER TABLE verification_cases             ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE verification_case_requirements ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE verification_case_steps        ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

-- The workspace reads its own, and changes none.
CREATE POLICY tenant_isolation ON verification_cases FOR SELECT TO tickevents_app
    USING (tenant_id = current_tenant_id());
CREATE POLICY tenant_isolation ON verification_case_requirements FOR SELECT TO tickevents_app
    USING (tenant_id = current_tenant_id());
CREATE POLICY tenant_isolation ON verification_case_steps FOR SELECT TO tickevents_app
    USING (tenant_id = current_tenant_id());
GRANT SELECT ON verification_cases, verification_case_requirements, verification_case_steps
    TO tickevents_app;

-- The functions run as this login, which row-level security binds as well. Steps are
-- never changed or removed, by anyone.
CREATE POLICY owner_read ON verification_cases FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_add ON verification_cases FOR INSERT TO CURRENT_USER WITH CHECK (true);
CREATE POLICY owner_change ON verification_cases FOR UPDATE TO CURRENT_USER
    USING (true) WITH CHECK (true);
CREATE POLICY owner_read ON verification_case_requirements FOR SELECT TO CURRENT_USER
    USING (true);
CREATE POLICY owner_add ON verification_case_requirements FOR INSERT TO CURRENT_USER
    WITH CHECK (true);
CREATE POLICY owner_read ON verification_case_steps FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_add ON verification_case_steps FOR INSERT TO CURRENT_USER
    WITH CHECK (true);
CREATE POLICY owner_read ON organizer_types FOR SELECT TO CURRENT_USER USING (true);

-- Cases with their workspace and type: one case, or the queue filtered by status
-- (`expired` for verified cases past their expiry at `at`) and reviewer (`assignee`, or
-- `unassigned`), newest first, `lim` from `off`. Nothing outside staff work.
CREATE FUNCTION console_verification_cases(one uuid, wanted text, assignee uuid,
                                           unassigned boolean, at timestamptz, lim integer,
                                           off integer)
    RETURNS TABLE (id uuid, number bigint, tenant_id uuid, tenant_name text,
                   tenant_status text, organizer_type_id uuid, organizer_type_name text,
                   country text, plan_reference text, sells_tickets boolean, status text,
                   assigned_to uuid, assigned_name text, submitted_at timestamptz,
                   decided_at timestamptz, expires_at timestamptz, version integer,
                   opened_at timestamptz, updated_at timestamptz, total bigint)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT c.id, c.number, t.id, t.name, t.status, c.organizer_type_id, ot.name,
               c.country, c.plan_reference, c.sells_tickets,
               CASE WHEN c.status = 'verified' AND c.expires_at <= at THEN 'expired'
                    ELSE c.status END,
               c.assigned_to, person_name(u.display_name, u.first_name, u.last_name),
               c.submitted_at, c.decided_at, c.expires_at, c.version, c.opened_at,
               c.updated_at, count(*) OVER ()
          FROM verification_cases c
          JOIN tenants t ON t.id = c.tenant_id
          JOIN organizer_types ot ON ot.id = c.organizer_type_id
          LEFT JOIN users u ON u.id = c.assigned_to
         WHERE acting_as_staff()
           AND (one IS NULL OR c.id = one)
           AND (wanted IS NULL
                OR (wanted = 'expired' AND c.status = 'verified' AND c.expires_at <= at)
                OR (wanted = 'verified' AND c.status = 'verified'
                    AND (c.expires_at IS NULL OR c.expires_at > at))
                OR (wanted NOT IN ('expired', 'verified') AND c.status = wanted))
           AND (assignee IS NULL OR c.assigned_to = assignee)
           AND (NOT unassigned OR c.assigned_to IS NULL)
         ORDER BY c.opened_at DESC, c.id DESC
         LIMIT lim OFFSET off;
    END;

-- What one case asks for. Nothing outside staff work.
CREATE FUNCTION console_verification_case_requirements(one uuid)
    RETURNS TABLE (requirement_id uuid)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT r.requirement_id FROM verification_case_requirements r
         WHERE r.case_id = one AND acting_as_staff()
         ORDER BY r.requirement_id;
    END;

-- The history of one case, oldest first. Nothing outside staff work.
CREATE FUNCTION console_verification_case_steps(one uuid)
    RETURNS TABLE (id uuid, action text, from_status text, to_status text,
                   assigned_to uuid, assigned_name text, reason text, evidence text,
                   expires_at timestamptz, taken_by uuid, taken_by_name text,
                   taken_at timestamptz)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT s.id, s.action, s.from_status, s.to_status, s.assigned_to,
               person_name(a.display_name, a.first_name, a.last_name), s.reason, s.evidence,
               s.expires_at, s.taken_by,
               person_name(b.display_name, b.first_name, b.last_name), s.taken_at
          FROM verification_case_steps s
          LEFT JOIN users a ON a.id = s.assigned_to
          JOIN users b ON b.id = s.taken_by
         WHERE s.case_id = one AND acting_as_staff()
         ORDER BY s.taken_at, s.id;
    END;

-- Opens a case for a workspace with the requirements that apply, its first step and an
-- unnamed entry in the workspace's history. Answers 'done', or why not: 'not_found'
-- (the workspace), 'closed' (the workspace is closed), 'open' (it has an open case).
-- NULL outside staff work.
CREATE FUNCTION console_open_verification_case(
        one uuid, tenant uuid, organizer_type uuid, in_country text, plan text,
        sells boolean, requirements uuid[], first_status text, by_user uuid,
        step uuid, reason text, at timestamptz, request uuid)
    RETURNS text
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        workspace_status text;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        IF first_status NOT IN ('not_required', 'not_submitted') THEN
            RAISE EXCEPTION 'a case opens as not required or not submitted'
                USING ERRCODE = 'check_violation';
        END IF;
        SELECT t.status INTO workspace_status FROM tenants t WHERE t.id = tenant FOR UPDATE;
        IF NOT FOUND THEN
            RETURN 'not_found';
        END IF;
        IF workspace_status = 'closed' THEN
            RETURN 'closed';
        END IF;
        IF EXISTS (SELECT 1 FROM verification_cases c
                    WHERE c.tenant_id = tenant
                      AND c.status IN ('not_submitted', 'pending_review', 'under_review',
                                       'information_required')) THEN
            RETURN 'open';
        END IF;
        INSERT INTO verification_cases
            (id, tenant_id, organizer_type_id, country, plan_reference, sells_tickets, status,
             opened_by, opened_at, updated_at)
        VALUES (one, tenant, organizer_type, in_country, plan, sells, first_status, by_user,
                at, at);
        INSERT INTO verification_case_requirements (case_id, tenant_id, requirement_id)
        SELECT one, tenant, r FROM unnest(requirements) AS r;
        INSERT INTO verification_case_steps
            (id, case_id, tenant_id, action, from_status, to_status, reason, taken_by,
             taken_at)
        VALUES (step, one, tenant, 'opened', NULL, first_status, reason, by_user, at);
        INSERT INTO audit_events
            (id, tenant_id, actor_user_id, action, target_kind, target_id, changes, request_id,
             occurred_at)
        VALUES (new_id(), tenant, NULL, 'verification.opened', 'verification_case', one,
                jsonb_build_object('status', first_status,
                                   'requirements', cardinality(requirements)),
                request, at);
        RETURN 'done';
    END
    $$;

-- Takes one step on a case that is still at the status and version it was decided on,
-- with an unnamed entry in the workspace's history. Answers 'done', 'not_found', or
-- 'stale' when the case moved in the meantime. NULL outside staff work.
CREATE FUNCTION console_step_verification_case(
        one uuid, seen_version integer, seen_status text, step_action text,
        next_status text, assignee uuid, step_reason text, step_evidence text,
        expiry timestamptz, by_user uuid, step uuid, at timestamptz, request uuid)
    RETURNS text
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        held record;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        IF step_action NOT IN ('received', 'assigned', 'review_started',
                               'information_requested', 'verified', 'rejected') THEN
            RAISE EXCEPTION 'unknown step' USING ERRCODE = 'check_violation';
        END IF;
        SELECT c.tenant_id, c.status, c.version INTO held
          FROM verification_cases c WHERE c.id = one FOR UPDATE;
        IF NOT FOUND THEN
            RETURN 'not_found';
        END IF;
        IF held.status <> seen_status OR held.version <> seen_version THEN
            RETURN 'stale';
        END IF;
        UPDATE verification_cases c
           SET status = next_status,
               assigned_to = assignee,
               submitted_at = CASE WHEN step_action = 'received'
                                   THEN coalesce(c.submitted_at, at) ELSE c.submitted_at END,
               decided_by = CASE WHEN next_status IN ('verified', 'rejected')
                                 THEN by_user END,
               decided_at = CASE WHEN next_status IN ('verified', 'rejected') THEN at END,
               expires_at = CASE WHEN next_status = 'verified' THEN expiry END,
               version = c.version + 1,
               updated_at = at
         WHERE c.id = one;
        INSERT INTO verification_case_steps
            (id, case_id, tenant_id, action, from_status, to_status, assigned_to, reason,
             evidence, expires_at, taken_by, taken_at)
        VALUES (step, one, held.tenant_id, step_action, held.status, next_status, assignee,
                step_reason, step_evidence, expiry, by_user, at);
        INSERT INTO audit_events
            (id, tenant_id, actor_user_id, action, target_kind, target_id, changes, request_id,
             occurred_at)
        VALUES (new_id(), held.tenant_id, NULL, 'verification.' || step_action,
                'verification_case', one,
                jsonb_strip_nulls(jsonb_build_object(
                    'status', jsonb_build_object('from', held.status, 'to', next_status),
                    'expiresAt', expiry)),
                request, at);
        RETURN 'done';
    END
    $$;

REVOKE ALL ON FUNCTION
    console_verification_cases(uuid, text, uuid, boolean, timestamptz, integer, integer),
    console_verification_case_requirements(uuid),
    console_verification_case_steps(uuid),
    console_open_verification_case(uuid, uuid, uuid, text, text, boolean, uuid[], text, uuid,
                                   uuid, text, timestamptz, uuid),
    console_step_verification_case(uuid, integer, text, text, text, uuid, text, text,
                                   timestamptz, uuid, uuid, timestamptz, uuid)
    FROM PUBLIC;
GRANT EXECUTE ON FUNCTION
    console_verification_cases(uuid, text, uuid, boolean, timestamptz, integer, integer),
    console_verification_case_requirements(uuid),
    console_verification_case_steps(uuid),
    console_open_verification_case(uuid, uuid, uuid, text, text, boolean, uuid[], text, uuid,
                                   uuid, text, timestamptz, uuid),
    console_step_verification_case(uuid, integer, text, text, text, uuid, text, text,
                                   timestamptz, uuid, uuid, timestamptz, uuid)
    TO tickevents_app;
