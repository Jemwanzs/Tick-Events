-- The register of people, P04-M3 part 4 (D-292).
--
-- Every account on Tick'Events, for staff: masked, through named functions that run as
-- the owner of the schema and answer only inside a staff transaction (ADR 0010). The
-- full address comes from one function, which records the reveal. Restricting an
-- account, restoring it and ending its sessions come from two more, which make the
-- change, end the sessions, tell the person by email, write it into the person's own
-- activity and record it for staff, in one transaction. None of them touches a staff
-- account, which is managed under Staff (D-193, D-194), and none reads a password,
-- a code, a recovery code or a passkey's key.

-- The functions run as this login, which row-level security binds as well.
CREATE POLICY owner_change ON users FOR UPDATE TO CURRENT_USER USING (true) WITH CHECK (true);
CREATE POLICY owner_read ON sessions FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_remove ON sessions FOR DELETE TO CURRENT_USER USING (true);
CREATE POLICY owner_read ON passkeys FOR SELECT TO CURRENT_USER USING (true);
-- The person's own activity says what Tick'Events did.
CREATE POLICY owner_record ON account_events FOR INSERT TO CURRENT_USER WITH CHECK (true);
-- Emails about a person's own account, as other account emails are.
CREATE POLICY owner_account_notice ON jobs FOR INSERT TO CURRENT_USER
    WITH CHECK (tenant_id IS NULL AND kind = 'account.email');

-- Every account, masked; or the one with a full address, so that support finds the
-- person who writes in. Filtering, sorting and pages are the caller's.
CREATE FUNCTION console_users(address text)
    RETURNS TABLE (id uuid, name text, email text, verified boolean, status text,
                   staff boolean, second_step boolean, memberships bigint,
                   created_at timestamptz, last_active_at timestamptz)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT u.id, coalesce(person_name(u.display_name, u.first_name, u.last_name), ''),
               masked_email(u.email), u.email_verified_at IS NOT NULL, u.status, u.is_staff,
               u.has_second_step,
               (SELECT count(*) FROM memberships m
                 WHERE m.user_id = u.id AND m.status <> 'ended'),
               u.created_at,
               greatest((SELECT max(s.last_used_at) FROM sessions s WHERE s.user_id = u.id),
                        (SELECT max(m.last_active_at) FROM memberships m WHERE m.user_id = u.id))
          FROM users u
         WHERE acting_as_staff() AND (address IS NULL OR lower(u.email) = lower(address));
    END;

-- One account's workspaces, with the state of each membership apart from the
-- account's own (P005 §12).
CREATE FUNCTION console_user_memberships(person uuid)
    RETURNS TABLE (tenant_id uuid, tenant_name text, tenant_status text, status text,
                   owner boolean, administrator boolean, joined_at timestamptz)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT t.id, t.name, t.status, m.status,
               EXISTS (SELECT 1 FROM membership_roles r
                        WHERE r.tenant_id = m.tenant_id AND r.membership_id = m.id
                          AND r.role = 'owner'),
               EXISTS (SELECT 1 FROM membership_roles r
                        WHERE r.tenant_id = m.tenant_id AND r.membership_id = m.id
                          AND r.role = 'administrator'),
               m.joined_at
          FROM memberships m
          JOIN tenants t ON t.id = m.tenant_id
         WHERE m.user_id = person AND acting_as_staff()
         ORDER BY m.status = 'ended', lower(t.name), t.id;
    END;

-- How the account signs in, counted: open sessions and passkeys. Nothing secret.
CREATE FUNCTION console_user_security(person uuid)
    RETURNS TABLE (sessions bigint, passkeys bigint)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT (SELECT count(*) FROM sessions s WHERE s.user_id = person AND s.expires_at > now()),
               (SELECT count(*) FROM passkeys p WHERE p.user_id = person)
         WHERE acting_as_staff();
    END;

-- The full address of one account, with a reason, recorded here in the same
-- transaction. Nothing for a missing account.
CREATE FUNCTION console_reveal_user_email(person uuid, reason text, event_id uuid, request uuid)
    RETURNS text
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        address text;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        IF reason IS NULL OR btrim(reason) = '' OR char_length(reason) > 1000 THEN
            RAISE EXCEPTION 'a reason is required' USING ERRCODE = 'check_violation';
        END IF;
        SELECT u.email INTO address FROM users u WHERE u.id = person;
        IF address IS NULL THEN
            RETURN NULL;
        END IF;
        INSERT INTO platform_events
            (id, actor_user_id, action, target_kind, target_id, reason, changes, request_id)
        VALUES (event_id, current_user_id(), 'user.contact_revealed', 'user', person,
                btrim(reason), '{}', request);
        RETURN address;
    END;
    $$;

-- Restricts an active account, or restores a restricted one. Restricting ends every
-- session. Returns how many sessions ended, or NULL when nothing changed: outside staff
-- work, for a staff account, or when the account is not in the state the caller read.
CREATE FUNCTION console_set_user_status(person uuid, from_status text, to_status text,
                                        reason text, event_id uuid, request uuid)
    RETURNS integer
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        ended integer := 0;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        IF NOT coalesce((from_status = 'active' AND to_status = 'disabled')
                        OR (from_status = 'disabled' AND to_status = 'active'), false) THEN
            RAISE EXCEPTION 'staff do not make this change' USING ERRCODE = 'check_violation';
        END IF;
        IF reason IS NULL OR btrim(reason) = '' OR char_length(reason) > 1000 THEN
            RAISE EXCEPTION 'a reason is required' USING ERRCODE = 'check_violation';
        END IF;
        UPDATE users SET status = to_status, updated_at = now()
         WHERE id = person AND status = from_status AND NOT is_staff;
        IF NOT FOUND THEN
            RETURN NULL;
        END IF;
        IF to_status = 'disabled' THEN
            DELETE FROM sessions WHERE user_id = person;
            GET DIAGNOSTICS ended = ROW_COUNT;
        END IF;
        INSERT INTO account_events (id, user_id, action, changes, request_id)
        VALUES (new_id(), person,
                CASE to_status WHEN 'disabled' THEN 'account.restricted' ELSE 'account.restored' END,
                '{}', request);
        INSERT INTO jobs (id, kind, tenant_id, user_id, payload, run_at, request_id)
        VALUES (new_id(), 'account.email', NULL, person,
                jsonb_build_object('notice', CASE to_status WHEN 'disabled'
                                                 THEN 'account_restricted'
                                                 ELSE 'account_restored' END),
                now(), request);
        INSERT INTO platform_events
            (id, actor_user_id, action, target_kind, target_id, reason, changes, request_id)
        VALUES (event_id, current_user_id(),
                CASE to_status WHEN 'disabled' THEN 'user.restricted' ELSE 'user.restored' END,
                'user', person, btrim(reason),
                jsonb_build_object('status', jsonb_build_object(
                                       'from', CASE from_status WHEN 'disabled' THEN 'restricted'
                                                                ELSE from_status END,
                                       'to', CASE to_status WHEN 'disabled' THEN 'restricted'
                                                            ELSE to_status END),
                                   'sessions', ended),
                request);
        RETURN ended;
    END;
    $$;

-- Ends every session of an account that is not staff, which stays usable: its owner
-- signs in again. Returns how many ended, or NULL outside staff work, for a staff
-- account or a missing one.
CREATE FUNCTION console_end_user_sessions(person uuid, reason text, event_id uuid,
                                          request uuid)
    RETURNS integer
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        ended integer;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        IF reason IS NULL OR btrim(reason) = '' OR char_length(reason) > 1000 THEN
            RAISE EXCEPTION 'a reason is required' USING ERRCODE = 'check_violation';
        END IF;
        -- Held, so that the account does not become staff meanwhile.
        PERFORM 1 FROM users WHERE id = person AND NOT is_staff FOR UPDATE;
        IF NOT FOUND THEN
            RETURN NULL;
        END IF;
        DELETE FROM sessions WHERE user_id = person;
        GET DIAGNOSTICS ended = ROW_COUNT;
        INSERT INTO account_events (id, user_id, action, changes, request_id)
        VALUES (new_id(), person, 'session.ended_by_staff',
                jsonb_build_object('sessions', ended), request);
        INSERT INTO jobs (id, kind, tenant_id, user_id, payload, run_at, request_id)
        VALUES (new_id(), 'account.email', NULL, person,
                jsonb_build_object('notice', 'signed_out_by_staff'), now(), request);
        INSERT INTO platform_events
            (id, actor_user_id, action, target_kind, target_id, reason, changes, request_id)
        VALUES (event_id, current_user_id(), 'user.signed_out', 'user', person, btrim(reason),
                jsonb_build_object('sessions', ended), request);
        RETURN ended;
    END;
    $$;

REVOKE ALL ON FUNCTION console_users(text), console_user_memberships(uuid),
    console_user_security(uuid), console_reveal_user_email(uuid, text, uuid, uuid),
    console_set_user_status(uuid, text, text, text, uuid, uuid),
    console_end_user_sessions(uuid, text, uuid, uuid)
    FROM PUBLIC;
GRANT EXECUTE ON FUNCTION console_users(text), console_user_memberships(uuid),
    console_user_security(uuid), console_reveal_user_email(uuid, text, uuid, uuid),
    console_set_user_status(uuid, text, text, text, uuid, uuid),
    console_end_user_sessions(uuid, text, uuid, uuid)
    TO tickevents_app;
