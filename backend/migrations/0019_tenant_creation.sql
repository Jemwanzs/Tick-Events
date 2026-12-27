-- Controlled creation of workspaces, P04-M3 part 3 (D-291).
--
-- Staff set up a workspace for an organizer. It starts as a draft with no members, and
-- its owner arrives only by invitation: whoever accepts must hold the invited address,
-- confirmed, and sign in with two steps, as for any invitation. Nobody gets a password
-- from staff, and staff never pick an existing account. Everything happens in one
-- function that runs as the owner of the schema (ADR 0010), so the workspace, the
-- invitation, its email, both histories and the record for staff are made together or
-- not at all.

-- An invitation without a sender was sent by Tick'Events when it set up the workspace.
-- Only the functions below make one: the application's login cannot.
ALTER TABLE invitations ALTER COLUMN invited_by DROP NOT NULL;

CREATE FUNCTION check_invitation_sender() RETURNS trigger
    LANGUAGE plpgsql SET search_path = pg_catalog, public
    AS $$
    BEGIN
        IF NEW.invited_by IS NULL AND current_user = 'tickevents_app'
           AND (TG_OP = 'INSERT' OR OLD.invited_by IS NOT NULL) THEN
            RAISE EXCEPTION 'only Tick''Events sends an invitation without a sender'
                USING ERRCODE = 'insufficient_privilege';
        END IF;
        RETURN NEW;
    END;
    $$;
CREATE TRIGGER invitations_sender BEFORE INSERT OR UPDATE OF invited_by ON invitations
    FOR EACH ROW EXECUTE FUNCTION check_invitation_sender();

-- The functions run as this login, which row-level security binds as well.
CREATE POLICY owner_create ON tenants FOR INSERT TO CURRENT_USER WITH CHECK (true);
CREATE POLICY owner_create ON invitations FOR INSERT TO CURRENT_USER WITH CHECK (true);
CREATE POLICY owner_change ON invitations FOR UPDATE TO CURRENT_USER USING (true) WITH CHECK (true);
CREATE POLICY owner_create ON invitation_roles FOR INSERT TO CURRENT_USER WITH CHECK (true);
CREATE POLICY owner_read ON invitation_links FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_remove ON invitation_links FOR DELETE TO CURRENT_USER USING (true);

-- A retried creation finds the workspace the first attempt made, in the record for staff.
CREATE POLICY owner_read ON platform_events FOR SELECT TO CURRENT_USER USING (true);
CREATE INDEX platform_events_creation_key_idx ON platform_events ((changes->>'key'))
    WHERE action = 'tenant.created';

-- Withdraws any open invitation Tick'Events sent for the workspace, and invites the
-- address as its owner. Called only by the two functions below.
CREATE FUNCTION invite_tenant_owner(tenant uuid, email text, invitation uuid,
                                    expires timestamptz, request uuid)
    RETURNS void
    LANGUAGE plpgsql VOLATILE SET search_path = pg_catalog, public
    AS $$
    BEGIN
        IF email IS NULL OR char_length(btrim(email)) NOT BETWEEN 3 AND 254
           OR btrim(email) !~ '^[^@\s]+@[^@\s]+$' THEN
            RAISE EXCEPTION 'an address is required' USING ERRCODE = 'check_violation';
        END IF;
        IF expires IS NULL OR expires <= now() THEN
            RAISE EXCEPTION 'an invitation must last' USING ERRCODE = 'check_violation';
        END IF;
        DELETE FROM invitation_links l
         USING invitations i
         WHERE l.tenant_id = tenant AND l.invitation_id = i.id
           AND i.tenant_id = tenant AND i.invited_by IS NULL AND i.status = 'pending';
        UPDATE invitations SET status = 'revoked', updated_at = now()
         WHERE tenant_id = tenant AND invited_by IS NULL AND status = 'pending';
        INSERT INTO invitations (id, tenant_id, email, invited_by, sent_at, expires_at)
        VALUES (invitation, tenant, btrim(email), NULL, now(), expires);
        INSERT INTO invitation_roles (id, tenant_id, invitation_id, role)
        VALUES (new_id(), tenant, invitation, 'owner');
        INSERT INTO jobs (id, kind, tenant_id, user_id, payload, run_at, request_id)
        VALUES (new_id(), 'workspace.email', tenant, current_user_id(),
                jsonb_build_object('notice', 'workspace_offered', 'invitation', invitation),
                now(), request);
        -- The address stays out of the trail, as for other invitations.
        INSERT INTO audit_events
            (id, tenant_id, actor_user_id, action, target_kind, target_id, changes, request_id)
        VALUES (new_id(), tenant, NULL, 'invitation.sent', 'invitation', invitation,
                jsonb_build_object('access', jsonb_build_object(
                    'from', '[]'::jsonb, 'to', jsonb_build_array('role owner'))),
                request);
    END;
    $$;

-- Creates a draft workspace and invites its owner. Returns the workspace, or NULL
-- outside staff work. A retry with the same key, by the same person, returns the
-- workspace the first one made. A second workspace of the same name for an address
-- that has not yet accepted the first is refused.
CREATE FUNCTION console_create_tenant(tenant uuid, name text, email text, invitation uuid,
                                      expires timestamptz, reason text, key uuid,
                                      event_id uuid, request uuid)
    RETURNS uuid
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        made uuid;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        IF key IS NULL THEN
            RAISE EXCEPTION 'a request key is required' USING ERRCODE = 'check_violation';
        END IF;
        IF reason IS NULL OR btrim(reason) = '' OR char_length(reason) > 1000 THEN
            RAISE EXCEPTION 'a reason is required' USING ERRCODE = 'check_violation';
        END IF;
        PERFORM pg_advisory_xact_lock(hashtextextended('tenant.create ' || key::text, 0));
        SELECT target_id INTO made FROM platform_events
         WHERE action = 'tenant.created' AND changes->>'key' = key::text
           AND actor_user_id = current_user_id();
        IF FOUND THEN
            RETURN made;
        END IF;
        PERFORM pg_advisory_xact_lock(hashtextextended('tenant.owner ' || lower(btrim(email)), 0));
        IF EXISTS (
            SELECT 1 FROM tenants t
              JOIN invitations i ON i.tenant_id = t.id
             WHERE t.status = 'draft' AND lower(t.name) = lower(btrim(console_create_tenant.name))
               AND i.invited_by IS NULL AND i.status = 'pending' AND i.expires_at > now()
               AND lower(i.email) = lower(btrim(console_create_tenant.email))) THEN
            RAISE EXCEPTION 'this address already has a workspace of this name to accept'
                USING ERRCODE = 'unique_violation', CONSTRAINT = 'tenant_owner_pending';
        END IF;
        INSERT INTO tenants (id, name) VALUES (tenant, btrim(console_create_tenant.name));
        INSERT INTO audit_events
            (id, tenant_id, actor_user_id, action, target_kind, target_id, changes, request_id)
        VALUES (new_id(), tenant, NULL, 'workspace.created', 'workspace', tenant, '{}', request);
        PERFORM invite_tenant_owner(tenant, email, invitation, expires, request);
        INSERT INTO platform_events
            (id, actor_user_id, action, target_kind, target_id, reason, changes, request_id)
        VALUES (event_id, current_user_id(), 'tenant.created', 'tenant', tenant, btrim(reason),
                jsonb_build_object('key', key, 'invitation', invitation), request);
        RETURN tenant;
    END;
    $$;

-- Invites an owner again, to the same or another address, for a draft workspace that
-- has none: the invitation expired, went astray or named the wrong person. The one
-- before stops working. Returns the invitation, or NULL when the workspace is not
-- waiting for an owner, or outside staff work.
CREATE FUNCTION console_invite_tenant_owner(tenant uuid, email text, invitation uuid,
                                            expires timestamptz, reason text,
                                            event_id uuid, request uuid)
    RETURNS uuid
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        IF reason IS NULL OR btrim(reason) = '' OR char_length(reason) > 1000 THEN
            RAISE EXCEPTION 'a reason is required' USING ERRCODE = 'check_violation';
        END IF;
        -- Held, so that nobody accepts the old invitation while it is replaced.
        PERFORM 1 FROM tenants WHERE id = tenant AND status = 'draft' FOR UPDATE;
        IF NOT FOUND OR EXISTS (
            SELECT 1 FROM memberships m
              JOIN membership_roles r ON r.tenant_id = m.tenant_id AND r.membership_id = m.id
             WHERE m.tenant_id = tenant AND m.status = 'active' AND r.role = 'owner') THEN
            RETURN NULL;
        END IF;
        PERFORM invite_tenant_owner(tenant, email, invitation, expires, request);
        INSERT INTO platform_events
            (id, actor_user_id, action, target_kind, target_id, reason, changes, request_id)
        VALUES (event_id, current_user_id(), 'tenant.owner_invited', 'tenant', tenant,
                btrim(reason), jsonb_build_object('invitation', invitation), request);
        RETURN invitation;
    END;
    $$;

-- The latest invitation Tick'Events sent for a workspace that has no active owner,
-- address masked, while nobody has accepted it. For Organizer 360.
CREATE FUNCTION console_tenant_owner_invitation(tenant uuid)
    RETURNS TABLE (id uuid, email text, sent_at timestamptz, expires_at timestamptz)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT i.id, masked_email(i.email), i.sent_at, i.expires_at
          FROM invitations i
         WHERE i.tenant_id = tenant AND i.invited_by IS NULL AND i.status = 'pending'
           AND acting_as_staff()
           AND NOT EXISTS (
               SELECT 1 FROM memberships m
                 JOIN membership_roles r ON r.tenant_id = m.tenant_id AND r.membership_id = m.id
                WHERE m.tenant_id = tenant AND m.status = 'active' AND r.role = 'owner')
         ORDER BY i.sent_at DESC, i.id DESC
         LIMIT 1;
    END;

REVOKE ALL ON FUNCTION invite_tenant_owner(uuid, text, uuid, timestamptz, uuid) FROM PUBLIC;
REVOKE ALL ON FUNCTION
    console_create_tenant(uuid, text, text, uuid, timestamptz, text, uuid, uuid, uuid),
    console_invite_tenant_owner(uuid, text, uuid, timestamptz, text, uuid, uuid),
    console_tenant_owner_invitation(uuid)
    FROM PUBLIC;
GRANT EXECUTE ON FUNCTION
    console_create_tenant(uuid, text, text, uuid, timestamptz, text, uuid, uuid, uuid),
    console_invite_tenant_owner(uuid, text, uuid, timestamptz, text, uuid, uuid),
    console_tenant_owner_invitation(uuid)
    TO tickevents_app;
