-- Inviting people to the staff (P04-M2, D-191 to D-193).
--
-- Until now only the server command could make anyone staff. Now the application may,
-- in two named ways and no other: staff with the right to manage staff invite an
-- address, and the person who holds the link accepts while signed in with that
-- address. Who may invite whom, and which invitations wait for a second person, is in
-- code, where tests check it. What the database adds: nobody becomes staff without an
-- invitation they accepted in that same transaction, and nobody stops being staff
-- through the application.

CREATE TABLE staff_invitations (
    id           uuid        PRIMARY KEY,
    email        text        NOT NULL CHECK (char_length(email) BETWEEN 3 AND 254),
    invited_by   uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    reason       text        NOT NULL CHECK (char_length(btrim(reason)) BETWEEN 1 AND 1000),
    -- awaiting_approval: a role of D-193 is offered and no email went out yet.
    status       text        NOT NULL CHECK (status IN (
                                 'awaiting_approval', 'pending', 'accepted', 'withdrawn')),
    -- Set when the email goes out; the link works until expires_at.
    sent_at      timestamptz,
    expires_at   timestamptz,
    accepted_by  uuid        REFERENCES users (id) ON DELETE RESTRICT,
    accepted_at  timestamptz,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT staff_invitations_sent
        CHECK ((sent_at IS NULL) = (status = 'awaiting_approval')
               AND (expires_at IS NULL) = (sent_at IS NULL)),
    CONSTRAINT staff_invitations_accepted
        CHECK ((status = 'accepted') = (accepted_by IS NOT NULL)
               AND (accepted_by IS NULL) = (accepted_at IS NULL))
);
CREATE INDEX staff_invitations_email_idx ON staff_invitations (lower(email));
CREATE INDEX staff_invitations_created_at_idx ON staff_invitations (created_at DESC, id DESC);

CREATE TABLE staff_invitation_roles (
    invitation_id  uuid NOT NULL REFERENCES staff_invitations (id) ON DELETE RESTRICT,
    role           text NOT NULL CHECK (role IN (
                       'platform_owner', 'super_administrator', 'operations_administrator',
                       'security_administrator', 'finance_administrator',
                       'support_administrator', 'compliance_administrator', 'platform_auditor')),
    PRIMARY KEY (invitation_id, role)
);

-- What the email's link holds, as a hash. A repeated job may add a second one; all go
-- when the invitation is accepted, withdrawn or sent again.
CREATE TABLE staff_invitation_links (
    id             uuid        PRIMARY KEY,
    invitation_id  uuid        NOT NULL REFERENCES staff_invitations (id) ON DELETE RESTRICT,
    secret_hash    bytea       NOT NULL UNIQUE CHECK (octet_length(secret_hash) = 32),
    created_at     timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX staff_invitation_links_invitation_id_idx ON staff_invitation_links (invitation_id);

ALTER TABLE staff_invitations      ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE staff_invitation_roles ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE staff_invitation_links ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

-- The invitation whose link the transaction holds. Runs with the caller's rights, so
-- it finds the one link that matches and nothing else.
CREATE FUNCTION linked_staff_invitation() RETURNS uuid
    LANGUAGE sql STABLE PARALLEL SAFE
    RETURN (SELECT invitation_id FROM staff_invitation_links WHERE secret_hash = current_secret());

-- Staff, in a staff transaction. Who may do what is checked in code.
CREATE POLICY staff_read ON staff_invitations FOR SELECT TO tickevents_app
    USING (acting_as_staff());
CREATE POLICY staff_invite ON staff_invitations FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND invited_by = current_user_id()
                AND status IN ('awaiting_approval', 'pending') AND accepted_by IS NULL);
-- Sending, sending again and withdrawing. Accepting is the invited person's alone.
CREATE POLICY staff_manage ON staff_invitations FOR UPDATE TO tickevents_app
    USING (acting_as_staff())
    WITH CHECK (acting_as_staff() AND status IN ('pending', 'withdrawn') AND accepted_by IS NULL);
-- Whoever holds the link sees the invitation, and accepts it as themselves.
CREATE POLICY by_link ON staff_invitations FOR SELECT TO tickevents_app
    USING (id = linked_staff_invitation());
CREATE POLICY accepting ON staff_invitations FOR UPDATE TO tickevents_app
    USING (id = linked_staff_invitation())
    WITH CHECK (id = linked_staff_invitation() AND status = 'accepted'
                AND accepted_by = current_user_id());

CREATE POLICY staff_read ON staff_invitation_roles FOR SELECT TO tickevents_app
    USING (acting_as_staff());
CREATE POLICY staff_invite ON staff_invitation_roles FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND EXISTS (
        SELECT 1 FROM staff_invitations i
         WHERE i.id = invitation_id AND i.invited_by = current_user_id()));
CREATE POLICY by_link ON staff_invitation_roles FOR SELECT TO tickevents_app
    USING (invitation_id = linked_staff_invitation());

CREATE POLICY by_secret ON staff_invitation_links FOR SELECT TO tickevents_app
    USING (secret_hash = current_secret());
CREATE POLICY staff_read ON staff_invitation_links FOR SELECT TO tickevents_app
    USING (acting_as_staff());
CREATE POLICY staff_send ON staff_invitation_links FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff());
CREATE POLICY staff_drop ON staff_invitation_links FOR DELETE TO tickevents_app
    USING (acting_as_staff());

GRANT SELECT,
      INSERT (id, email, invited_by, reason, status, sent_at, expires_at, created_at, updated_at),
      UPDATE (status, sent_at, expires_at, accepted_by, accepted_at, updated_at)
   ON staff_invitations TO tickevents_app;
GRANT SELECT, INSERT ON staff_invitation_roles TO tickevents_app;
GRANT SELECT, INSERT, DELETE ON staff_invitation_links TO tickevents_app;

-- Accepting gives the person the roles offered, to themselves, while the link is still
-- in hand: accepting removes it, so this cannot be repeated later.
CREATE POLICY accepting ON staff_roles FOR INSERT TO tickevents_app
    WITH CHECK (user_id = current_user_id() AND EXISTS (
        SELECT 1 FROM staff_invitations i
          JOIN staff_invitation_roles r ON r.invitation_id = i.id
         WHERE i.id = linked_staff_invitation() AND i.status = 'accepted'
           AND i.accepted_by = current_user_id() AND r.role = staff_roles.role));
GRANT INSERT ON staff_roles TO tickevents_app;

-- The application becomes able to set is_staff, and only like this: to true, for the
-- person who accepted the invitation of the link held. Never back to false (D-194).
GRANT UPDATE (is_staff) ON users TO tickevents_app;

CREATE FUNCTION users_staff_by_invitation() RETURNS trigger
    LANGUAGE plpgsql AS $$
BEGIN
    IF current_user = 'tickevents_app' THEN
        IF NOT NEW.is_staff THEN
            RAISE EXCEPTION 'a staff account stays one' USING ERRCODE = 'check_violation',
                CONSTRAINT = 'users_staff_stays';
        END IF;
        IF NOT EXISTS (SELECT 1 FROM staff_invitations
                        WHERE id = linked_staff_invitation() AND status = 'accepted'
                          AND accepted_by = NEW.id) THEN
            RAISE EXCEPTION 'only an accepted invitation makes someone staff'
                USING ERRCODE = 'check_violation', CONSTRAINT = 'users_staff_by_invitation';
        END IF;
    END IF;
    RETURN NEW;
END
$$;
CREATE TRIGGER users_staff_by_invitation BEFORE UPDATE OF is_staff ON users
    FOR EACH ROW WHEN (OLD.is_staff IS DISTINCT FROM NEW.is_staff)
    EXECUTE FUNCTION users_staff_by_invitation();
