-- Support cases (P04-M7 part 1, D-329, P005 §27).
--
-- A case belongs to the account that opened it, optionally about one workspace that
-- account was an active member of, whatever that workspace's state, so that the owner
-- of a suspended workspace can still ask for help. Only that person and staff see it.
-- The workspace is a reference and grants nothing: the rows are the person's own, as
-- account_events are, and no other member of the workspace reads them.
--
-- What the person sees is kept apart from what staff write for each other. Messages to
-- and from the person are in support_case_messages. Internal notes are in a table the
-- application login cannot read at all, and the status history is for staff too: only
-- the console_* functions below return them, inside a staff transaction (ADR 0010).
-- Which move may follow which is decided by the services; the functions apply a move
-- only to the status and version it was decided on, so two people never both move a
-- case.

CREATE TABLE support_cases (
    id            uuid        PRIMARY KEY,
    -- How everyone refers to it, shown as S-12.
    number        bigint      GENERATED ALWAYS AS IDENTITY UNIQUE,
    requester_id  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    -- What the case is about, if one workspace. Not ownership.
    workspace_id  uuid        REFERENCES tenants (id) ON DELETE RESTRICT,
    -- Those of D-329; later phases add theirs. The words are in code.
    category      text        NOT NULL CHECK (category IN (
                                  'account_access', 'verification', 'commercial', 'technical',
                                  'security', 'general')),
    subject       text        NOT NULL CHECK (char_length(subject) BETWEEN 1 AND 150),
    -- Set by staff; every case opens as normal.
    priority      text        NOT NULL DEFAULT 'normal'
                                  CHECK (priority IN ('low', 'normal', 'high', 'urgent')),
    -- The statuses of P005 §27.
    status        text        NOT NULL DEFAULT 'open' CHECK (status IN (
                                  'open', 'assigned', 'in_progress', 'awaiting_customer',
                                  'awaiting_internal_review', 'resolved', 'closed',
                                  'reopened')),
    -- The member of staff who has it, if anyone.
    assigned_to   uuid        REFERENCES users (id) ON DELETE RESTRICT,
    -- What staff wrote when they resolved it, for the person to read.
    resolution    text        CHECK (char_length(resolution) BETWEEN 1 AND 2000),
    resolved_at   timestamptz,
    closed_at     timestamptz,
    version       integer     NOT NULL DEFAULT 1 CHECK (version > 0),
    opened_at     timestamptz NOT NULL,
    updated_at    timestamptz NOT NULL,
    CONSTRAINT support_cases_resolved CHECK (
        status <> 'resolved' OR (resolved_at IS NOT NULL AND resolution IS NOT NULL)),
    CONSTRAINT support_cases_closed CHECK ((status = 'closed') = (closed_at IS NOT NULL))
);

CREATE INDEX support_cases_requester ON support_cases (requester_id, updated_at DESC);
CREATE INDEX support_cases_workspace ON support_cases (workspace_id);
CREATE INDEX support_cases_queue ON support_cases (updated_at DESC, id DESC);

-- What the person and staff write to each other. Staff sign as Tick'Events support
-- towards the person; the author is kept for staff.
CREATE TABLE support_case_messages (
    id         uuid        PRIMARY KEY,
    case_id    uuid        NOT NULL REFERENCES support_cases (id) ON DELETE RESTRICT,
    author_id  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    from_staff boolean     NOT NULL,
    body       text        NOT NULL CHECK (char_length(body) BETWEEN 1 AND 5000),
    sent_at    timestamptz NOT NULL
);

CREATE INDEX support_case_messages_case ON support_case_messages (case_id, sent_at);

-- What staff write for each other. Never shown to the person.
CREATE TABLE support_case_notes (
    id         uuid        PRIMARY KEY,
    case_id    uuid        NOT NULL REFERENCES support_cases (id) ON DELETE RESTRICT,
    author_id  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    body       text        NOT NULL CHECK (char_length(body) BETWEEN 1 AND 5000),
    written_at timestamptz NOT NULL
);

CREATE INDEX support_case_notes_case ON support_case_notes (case_id, written_at);

-- The history of status, assignee and priority, only ever added to. The person adds
-- the moves of their own replies and closing; staff read it.
CREATE TABLE support_case_events (
    id            uuid        PRIMARY KEY,
    case_id       uuid        NOT NULL REFERENCES support_cases (id) ON DELETE RESTRICT,
    action        text        NOT NULL CHECK (action IN (
                                  'opened', 'assigned', 'started', 'awaiting_customer',
                                  'awaiting_review', 'resolved', 'reopened', 'closed',
                                  'priority', 'replied')),
    from_status   text,
    to_status     text        NOT NULL,
    assigned_to   uuid        REFERENCES users (id) ON DELETE RESTRICT,
    from_priority text,
    to_priority   text,
    reason        text        CHECK (char_length(reason) BETWEEN 1 AND 1000),
    taken_by      uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    taken_at      timestamptz NOT NULL
);

CREATE INDEX support_case_events_case ON support_case_events (case_id, taken_at);

ALTER TABLE support_cases         ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE support_case_messages ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE support_case_notes    ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE support_case_events   ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

-- The person reads their own cases and opens new ones, as themselves, open, normal and
-- with nobody on it, about a workspace they are an active member of, if any.
CREATE POLICY own_read ON support_cases FOR SELECT TO tickevents_app
    USING (requester_id = current_user_id());
CREATE POLICY own_open ON support_cases FOR INSERT TO tickevents_app
    WITH CHECK (requester_id = current_user_id() AND status = 'open' AND priority = 'normal'
                AND assigned_to IS NULL AND resolution IS NULL AND resolved_at IS NULL
                AND closed_at IS NULL
                AND (workspace_id IS NULL
                     OR EXISTS (SELECT 1 FROM memberships m
                                 WHERE m.tenant_id = workspace_id
                                   AND m.user_id = current_user_id()
                                   AND m.status = 'active')));
-- Their replies and closing move only their own case while it is not closed. A reply
-- leaves the status as it was or sends the case back to staff; only staff resolve a
-- case or wait for the person.
CREATE POLICY own_move ON support_cases FOR UPDATE TO tickevents_app
    USING (requester_id = current_user_id() AND status <> 'closed')
    WITH CHECK (requester_id = current_user_id()
                AND status IN ('open', 'assigned', 'in_progress', 'awaiting_internal_review',
                               'reopened', 'closed'));
GRANT SELECT, INSERT (id, requester_id, workspace_id, category, subject, opened_at, updated_at),
      UPDATE (status, closed_at, version, updated_at)
   ON support_cases TO tickevents_app;

-- The messages of their own cases; they write as themselves, never as staff.
CREATE POLICY own_read ON support_case_messages FOR SELECT TO tickevents_app
    USING (EXISTS (SELECT 1 FROM support_cases c
                    WHERE c.id = case_id AND c.requester_id = current_user_id()));
CREATE POLICY own_write ON support_case_messages FOR INSERT TO tickevents_app
    WITH CHECK (author_id = current_user_id() AND NOT from_staff
                AND EXISTS (SELECT 1 FROM support_cases c
                             WHERE c.id = case_id AND c.requester_id = current_user_id()));
GRANT SELECT, INSERT (id, case_id, author_id, from_staff, body, sent_at)
   ON support_case_messages TO tickevents_app;

-- The moves of their own replies and closing, as themselves. They do not read the
-- history, which is for staff.
CREATE POLICY own_record ON support_case_events FOR INSERT TO tickevents_app
    WITH CHECK (taken_by = current_user_id() AND action IN ('opened', 'replied', 'closed')
                AND assigned_to IS NULL AND from_priority IS NULL AND to_priority IS NULL
                AND EXISTS (SELECT 1 FROM support_cases c
                             WHERE c.id = case_id AND c.requester_id = current_user_id()));
GRANT INSERT (id, case_id, action, from_status, to_status, reason, taken_by, taken_at)
   ON support_case_events TO tickevents_app;

-- The functions run as this login, which row-level security binds as well. Messages,
-- notes and history are never changed or removed, by anyone.
CREATE POLICY owner_read ON support_cases FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_change ON support_cases FOR UPDATE TO CURRENT_USER
    USING (true) WITH CHECK (true);
CREATE POLICY owner_read ON support_case_messages FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_add ON support_case_messages FOR INSERT TO CURRENT_USER
    WITH CHECK (true);
CREATE POLICY owner_read ON support_case_notes FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_add ON support_case_notes FOR INSERT TO CURRENT_USER WITH CHECK (true);
CREATE POLICY owner_read ON support_case_events FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_add ON support_case_events FOR INSERT TO CURRENT_USER WITH CHECK (true);

-- Cases with their person and workspace: one case, or the queue filtered by status
-- (`active` for every one not resolved or closed), category, priority, who has it
-- (`assignee`, or `unassigned`), and words in the subject or the number, most recently
-- changed first, `lim` from `off`. Nothing outside staff work.
CREATE FUNCTION console_support_cases(one uuid, wanted text, in_category text,
                                      in_priority text, assignee uuid, unassigned boolean,
                                      words text, lim integer, off integer)
    RETURNS TABLE (id uuid, number bigint, requester_id uuid, requester_name text,
                   workspace_id uuid, workspace_name text, workspace_status text,
                   category text, subject text, priority text, status text,
                   assigned_to uuid, assigned_name text, resolution text,
                   resolved_at timestamptz, closed_at timestamptz, version integer,
                   opened_at timestamptz, updated_at timestamptz, total bigint)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT c.id, c.number, c.requester_id,
               person_name(r.display_name, r.first_name, r.last_name), t.id, t.name,
               t.status, c.category, c.subject, c.priority, c.status, c.assigned_to,
               person_name(a.display_name, a.first_name, a.last_name), c.resolution,
               c.resolved_at, c.closed_at, c.version, c.opened_at, c.updated_at,
               count(*) OVER ()
          FROM support_cases c
          JOIN users r ON r.id = c.requester_id
          LEFT JOIN tenants t ON t.id = c.workspace_id
          LEFT JOIN users a ON a.id = c.assigned_to
         WHERE acting_as_staff()
           AND (one IS NULL OR c.id = one)
           AND (wanted IS NULL
                OR (wanted = 'active' AND c.status NOT IN ('resolved', 'closed'))
                OR c.status = wanted)
           AND (in_category IS NULL OR c.category = in_category)
           AND (in_priority IS NULL OR c.priority = in_priority)
           AND (assignee IS NULL OR c.assigned_to = assignee)
           AND (NOT unassigned OR c.assigned_to IS NULL)
           AND (words IS NULL
                OR strpos(lower(c.subject), lower(words)) > 0
                OR ltrim(upper(words), 'S-') = c.number::text)
         ORDER BY c.updated_at DESC, c.id DESC
         LIMIT lim OFFSET off;
    END;

-- The messages of one case, oldest first, with who wrote each. Nothing outside staff
-- work.
CREATE FUNCTION console_support_case_messages(one uuid)
    RETURNS TABLE (id uuid, from_staff boolean, author_name text, body text,
                   sent_at timestamptz)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT m.id, m.from_staff, person_name(u.display_name, u.first_name, u.last_name),
               m.body, m.sent_at
          FROM support_case_messages m
          JOIN users u ON u.id = m.author_id
         WHERE m.case_id = one AND acting_as_staff()
         ORDER BY m.sent_at, m.id;
    END;

-- The internal notes of one case, oldest first. Nothing outside staff work.
CREATE FUNCTION console_support_case_notes(one uuid)
    RETURNS TABLE (id uuid, author_name text, body text, written_at timestamptz)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT n.id, person_name(u.display_name, u.first_name, u.last_name), n.body,
               n.written_at
          FROM support_case_notes n
          JOIN users u ON u.id = n.author_id
         WHERE n.case_id = one AND acting_as_staff()
         ORDER BY n.written_at, n.id;
    END;

-- The history of one case, oldest first. Nothing outside staff work.
CREATE FUNCTION console_support_case_events(one uuid)
    RETURNS TABLE (id uuid, action text, from_status text, to_status text,
                   assigned_to uuid, assigned_name text, from_priority text,
                   to_priority text, reason text, taken_by_name text,
                   taken_at timestamptz)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT e.id, e.action, e.from_status, e.to_status, e.assigned_to,
               person_name(a.display_name, a.first_name, a.last_name), e.from_priority,
               e.to_priority, e.reason, person_name(b.display_name, b.first_name, b.last_name),
               e.taken_at
          FROM support_case_events e
          LEFT JOIN users a ON a.id = e.assigned_to
          JOIN users b ON b.id = e.taken_by
         WHERE e.case_id = one AND acting_as_staff()
         ORDER BY e.taken_at, e.id;
    END;

-- Takes one step on a case that is still at the status and version it was decided on:
-- a status, the assignee or the priority, with its entry in the history, and an email
-- to the person when it is resolved. Answers 'done', 'not_found', or 'stale' when the
-- case moved in the meantime. NULL outside staff work.
CREATE FUNCTION console_step_support_case(
        one uuid, seen_version integer, seen_status text, step_action text,
        next_status text, assignee uuid, next_priority text, summary text,
        step_reason text, by_user uuid, step uuid, at timestamptz, request uuid)
    RETURNS text
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        held record;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        IF step_action NOT IN ('assigned', 'started', 'awaiting_customer', 'awaiting_review',
                               'resolved', 'reopened', 'closed', 'priority') THEN
            RAISE EXCEPTION 'unknown step' USING ERRCODE = 'check_violation';
        END IF;
        SELECT c.requester_id, c.status, c.version, c.priority INTO held
          FROM support_cases c WHERE c.id = one FOR UPDATE;
        IF NOT FOUND THEN
            RETURN 'not_found';
        END IF;
        IF held.status <> seen_status OR held.version <> seen_version THEN
            RETURN 'stale';
        END IF;
        UPDATE support_cases c
           SET status = next_status,
               assigned_to = assignee,
               priority = next_priority,
               resolution = CASE WHEN next_status = 'resolved' THEN summary
                                 ELSE c.resolution END,
               resolved_at = CASE WHEN next_status = 'resolved' THEN at ELSE c.resolved_at END,
               closed_at = CASE WHEN next_status = 'closed' THEN at END,
               version = c.version + 1,
               updated_at = at
         WHERE c.id = one;
        INSERT INTO support_case_events
            (id, case_id, action, from_status, to_status, assigned_to, from_priority,
             to_priority, reason, taken_by, taken_at)
        VALUES (step, one, step_action, held.status, next_status, assignee,
                CASE WHEN next_priority <> held.priority THEN held.priority END,
                CASE WHEN next_priority <> held.priority THEN next_priority END,
                step_reason, by_user, at);
        IF step_action = 'resolved' THEN
            INSERT INTO jobs (id, kind, tenant_id, user_id, payload, run_at, request_id)
            VALUES (new_id(), 'account.email', NULL, held.requester_id,
                    jsonb_build_object('notice', 'support_resolved', 'case', one), at,
                    request);
        END IF;
        RETURN 'done';
    END
    $$;

-- Adds a reply that the person reads, signed as Tick'Events support, and moves the
-- case to `next_status` when that differs, with its entry in the history; the person
-- gets an email that names the case. Answers 'done', 'not_found', 'closed', or 'stale'
-- when the case moved in the meantime. NULL outside staff work.
CREATE FUNCTION console_reply_support_case(
        one uuid, seen_version integer, seen_status text, next_status text, words text,
        by_user uuid, message uuid, step uuid, at timestamptz, request uuid)
    RETURNS text
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        held record;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        SELECT c.requester_id, c.status, c.version, c.assigned_to INTO held
          FROM support_cases c WHERE c.id = one FOR UPDATE;
        IF NOT FOUND THEN
            RETURN 'not_found';
        END IF;
        IF held.status = 'closed' THEN
            RETURN 'closed';
        END IF;
        IF held.status <> seen_status OR held.version <> seen_version THEN
            RETURN 'stale';
        END IF;
        INSERT INTO support_case_messages (id, case_id, author_id, from_staff, body, sent_at)
        VALUES (message, one, by_user, true, words, at);
        UPDATE support_cases c
           SET status = next_status, version = c.version + 1, updated_at = at
         WHERE c.id = one;
        IF next_status <> held.status THEN
            INSERT INTO support_case_events
                (id, case_id, action, from_status, to_status, assigned_to, taken_by,
                 taken_at)
            VALUES (step, one, 'awaiting_customer', held.status, next_status,
                    held.assigned_to, by_user, at);
        END IF;
        INSERT INTO jobs (id, kind, tenant_id, user_id, payload, run_at, request_id)
        VALUES (new_id(), 'account.email', NULL, held.requester_id,
                jsonb_build_object('notice', 'support_replied', 'case', one), at, request);
        RETURN 'done';
    END
    $$;

-- Adds an internal note, in any status. Answers 'done' or 'not_found'. NULL outside
-- staff work.
CREATE FUNCTION console_note_support_case(one uuid, words text, by_user uuid, note uuid,
                                          at timestamptz)
    RETURNS text
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        IF NOT EXISTS (SELECT 1 FROM support_cases c WHERE c.id = one) THEN
            RETURN 'not_found';
        END IF;
        INSERT INTO support_case_notes (id, case_id, author_id, body, written_at)
        VALUES (note, one, by_user, words, at);
        RETURN 'done';
    END
    $$;

REVOKE ALL ON FUNCTION
    console_support_cases(uuid, text, text, text, uuid, boolean, text, integer, integer),
    console_support_case_messages(uuid),
    console_support_case_notes(uuid),
    console_support_case_events(uuid),
    console_step_support_case(uuid, integer, text, text, text, uuid, text, text, text, uuid,
                              uuid, timestamptz, uuid),
    console_reply_support_case(uuid, integer, text, text, text, uuid, uuid, uuid, timestamptz,
                               uuid),
    console_note_support_case(uuid, text, uuid, uuid, timestamptz)
    FROM PUBLIC;
GRANT EXECUTE ON FUNCTION
    console_support_cases(uuid, text, text, text, uuid, boolean, text, integer, integer),
    console_support_case_messages(uuid),
    console_support_case_notes(uuid),
    console_support_case_events(uuid),
    console_step_support_case(uuid, integer, text, text, text, uuid, text, text, text, uuid,
                              uuid, timestamptz, uuid),
    console_reply_support_case(uuid, integer, text, text, text, uuid, uuid, uuid, timestamptz,
                               uuid),
    console_note_support_case(uuid, text, uuid, uuid, timestamptz)
    TO tickevents_app;
