-- Changing staff roles, suspending staff and ending their sessions (D-193, D-194, D-196).
--
-- Who may do what is checked in code (D-191). The database adds what must hold whatever
-- the code does: only staff acting as staff change anyone's access, nobody changes their
-- own, and the last active platform owner keeps that role and stays unsuspended.

-- A suspended member keeps their roles and has no staff access until restored.
CREATE TABLE staff_suspensions (
    user_id       uuid        PRIMARY KEY,
    is_staff      boolean     NOT NULL DEFAULT true CHECK (is_staff),
    suspended_by  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    reason        text        NOT NULL CHECK (char_length(btrim(reason)) BETWEEN 1 AND 1000),
    suspended_at  timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (user_id, is_staff) REFERENCES users (id, is_staff) ON DELETE RESTRICT
);
ALTER TABLE staff_suspensions ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

-- Staff access now also needs not to be suspended. Everything that asked this before
-- asks it now, staff_role_holders() included.
CREATE OR REPLACE FUNCTION acting_as_staff() RETURNS boolean
    LANGUAGE sql STABLE PARALLEL SAFE
    RETURN coalesce(current_setting('app.staff', true), '') = 'on'
           AND EXISTS (SELECT 1 FROM staff_roles WHERE user_id = current_user_id())
           AND NOT EXISTS (SELECT 1 FROM staff_suspensions WHERE user_id = current_user_id());

-- In a staff transaction at all? Asked first by the policies below, which also apply to
-- everyone else's queries, so that those stop at a setting instead of a function call.
CREATE FUNCTION in_staff_transaction() RETURNS boolean
    LANGUAGE sql STABLE PARALLEL SAFE
    RETURN coalesce(current_setting('app.staff', true), '') = 'on';

-- Reading a suspension cannot ask acting_as_staff(), which reads suspensions itself.
-- staff_role_holders() asks it as the owner of the tables (D-190), so it answers
-- without asking these policies again. Everyone sees their own, which is how
-- acting_as_staff() finds it.
CREATE POLICY own ON staff_suspensions FOR SELECT TO tickevents_app
    USING (user_id = current_user_id());
CREATE POLICY staff_read ON staff_suspensions FOR SELECT TO tickevents_app
    USING (in_staff_transaction()
           AND EXISTS (SELECT 1 FROM staff_role_holders() h WHERE h.user_id = current_user_id()));
CREATE POLICY staff_suspend ON staff_suspensions FOR INSERT TO tickevents_app
    WITH CHECK (in_staff_transaction() AND acting_as_staff() AND suspended_by = current_user_id()
                AND user_id <> current_user_id());
CREATE POLICY staff_restore ON staff_suspensions FOR DELETE TO tickevents_app
    USING (in_staff_transaction() AND acting_as_staff() AND user_id <> current_user_id());
-- For staff_role_holders(), which runs as this login.
CREATE POLICY owner_read ON staff_suspensions FOR SELECT TO CURRENT_USER USING (true);
GRANT SELECT, INSERT (user_id, suspended_by, reason, suspended_at), DELETE
   ON staff_suspensions TO tickevents_app;

-- Other people's roles, to change them. Like suspensions, through staff_role_holders().
CREATE POLICY staff_read ON staff_roles FOR SELECT TO tickevents_app
    USING (in_staff_transaction()
           AND EXISTS (SELECT 1 FROM staff_role_holders() h WHERE h.user_id = current_user_id()));
CREATE POLICY staff_grant ON staff_roles FOR INSERT TO tickevents_app
    WITH CHECK (in_staff_transaction() AND acting_as_staff() AND user_id <> current_user_id());
CREATE POLICY staff_take ON staff_roles FOR DELETE TO tickevents_app
    USING (in_staff_transaction() AND acting_as_staff() AND user_id <> current_user_id());
GRANT DELETE ON staff_roles TO tickevents_app;

-- Ending another staff member's sessions. Their own they end from their account.
CREATE POLICY staff_end_read ON sessions FOR SELECT TO tickevents_app
    USING (in_staff_transaction() AND acting_as_staff() AND user_id <> current_user_id()
           AND EXISTS (SELECT 1 FROM users u WHERE u.id = sessions.user_id AND u.is_staff));
CREATE POLICY staff_end ON sessions FOR DELETE TO tickevents_app
    USING (in_staff_transaction() AND acting_as_staff() AND user_id <> current_user_id()
           AND EXISTS (SELECT 1 FROM users u WHERE u.id = sessions.user_id AND u.is_staff));

-- There is always an active platform owner who is not suspended, once there is one
-- (D-193). Staff acting as staff see every role and suspension through the policies
-- above; the other logins through theirs.
CREATE FUNCTION staff_keeps_an_owner() RETURNS trigger
    LANGUAGE plpgsql AS $$
BEGIN
    -- Only an owner going matters. OLD and NEW have the columns of their own table.
    IF TG_TABLE_NAME = 'staff_roles' THEN
        IF OLD.role <> 'platform_owner' THEN
            RETURN NULL;
        END IF;
    ELSIF NOT EXISTS (SELECT 1 FROM staff_roles
                       WHERE user_id = NEW.user_id AND role = 'platform_owner') THEN
        RETURN NULL;
    END IF;
    -- Two changes at once would each still see the other owner. The code takes the
    -- same lock first.
    PERFORM pg_advisory_xact_lock(hashtextextended('staff_access', 0));
    IF NOT EXISTS (
        SELECT 1 FROM staff_roles r JOIN users u ON u.id = r.user_id
         WHERE r.role = 'platform_owner' AND u.status = 'active'
           AND NOT EXISTS (SELECT 1 FROM staff_suspensions s WHERE s.user_id = r.user_id)
    ) THEN
        RAISE EXCEPTION 'the last platform owner stays one' USING ERRCODE = 'check_violation',
            CONSTRAINT = 'staff_last_owner';
    END IF;
    RETURN NULL;
END
$$;
CREATE TRIGGER staff_keeps_an_owner AFTER DELETE ON staff_roles
    FOR EACH ROW EXECUTE FUNCTION staff_keeps_an_owner();
CREATE TRIGGER staff_keeps_an_owner AFTER INSERT ON staff_suspensions
    FOR EACH ROW EXECUTE FUNCTION staff_keeps_an_owner();
