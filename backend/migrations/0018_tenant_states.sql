-- States set by staff, P04-M3 part 2 (D-199).
--
-- The trigger of migration 0010 lets the application's login make only the moves an
-- owner makes. Suspending a workspace and lifting a suspension are staff moves, so they
-- go through one function that runs as the owner of the schema (ADR 0010). It answers
-- only inside a staff transaction, makes only these two moves, and in the same
-- transaction records the change for the staff, writes it into the workspace's own
-- history without naming anyone, and queues an email to each active owner. The Rust
-- layer checks the permission and the second person; the database checks the
-- transaction and the move.
CREATE POLICY owner_change ON tenants FOR UPDATE TO CURRENT_USER USING (true) WITH CHECK (true);

-- The workspace sees that Tick'Events changed its state, not which staff member did.
CREATE POLICY owner_record ON audit_events FOR INSERT TO CURRENT_USER
    WITH CHECK (actor_user_id IS NULL);

-- Emails about a workspace, sent by the worker in that workspace, as other workspace
-- emails are.
CREATE POLICY owner_notice ON jobs FOR INSERT TO CURRENT_USER
    WITH CHECK (tenant_id IS NOT NULL AND kind = 'workspace.email'
                AND user_id = current_user_id());

-- A time-ordered id (UUID version 7), as the application makes them, for the rows this
-- function adds: history pages and the queue go by id. PostgreSQL 17 has no built-in.
CREATE FUNCTION new_id() RETURNS uuid
    LANGUAGE sql VOLATILE SET search_path = pg_catalog, public
    RETURN encode(
        set_bit(set_bit(
            overlay(uuid_send(gen_random_uuid())
                    PLACING substring(int8send(floor(extract(epoch FROM clock_timestamp()) * 1000)::bigint)
                                      FROM 3)
                    FROM 1 FOR 6),
            52, 1), 53, 1),
        'hex')::uuid;

-- Suspends an active or restricted workspace, for security or administrative reasons,
-- or lifts a suspension. Returns how many owners are told, or NULL when nothing changed:
-- outside staff work, or when the workspace is not in the state the caller read.
CREATE FUNCTION console_set_tenant_state(tenant uuid, from_state text, to_state text,
                                         kind text, reason text, approval uuid,
                                         event_id uuid, request uuid)
    RETURNS integer
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        notices integer;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        -- A missing value makes the test unknown, which refuses as well.
        IF NOT coalesce((from_state IN ('active', 'restricted') AND to_state = 'suspended'
                         AND kind IN ('security', 'administrative'))
                        OR (from_state = 'suspended' AND to_state = 'active'
                            AND kind IS NULL), false) THEN
            RAISE EXCEPTION 'staff do not make this move' USING ERRCODE = 'check_violation';
        END IF;
        IF reason IS NULL OR btrim(reason) = '' OR char_length(reason) > 1000 THEN
            RAISE EXCEPTION 'a reason is required' USING ERRCODE = 'check_violation';
        END IF;
        UPDATE tenants SET status = to_state, updated_at = now(), version = version + 1
         WHERE id = tenant AND status = from_state;
        IF NOT FOUND THEN
            RETURN NULL;
        END IF;
        INSERT INTO jobs (id, kind, tenant_id, user_id, payload, run_at, request_id)
        SELECT new_id(), 'workspace.email', tenant, current_user_id(),
               jsonb_build_object(
                   'notice', CASE to_state WHEN 'suspended' THEN 'workspace_suspended'
                                           ELSE 'workspace_restored' END,
                   'membership', m.id),
               now(), request
          FROM memberships m
         WHERE m.tenant_id = tenant AND m.status = 'active'
           AND EXISTS (SELECT 1 FROM membership_roles r
                        WHERE r.tenant_id = m.tenant_id AND r.membership_id = m.id
                          AND r.role = 'owner');
        GET DIAGNOSTICS notices = ROW_COUNT;
        INSERT INTO audit_events
            (id, tenant_id, actor_user_id, action, target_kind, target_id, changes, request_id)
        VALUES (new_id(), tenant, NULL,
                CASE to_state WHEN 'suspended' THEN 'workspace.suspended'
                              ELSE 'workspace.unsuspended' END,
                'tenant', tenant,
                jsonb_build_object('state', jsonb_build_object('from', from_state, 'to', to_state)),
                request);
        INSERT INTO platform_events
            (id, actor_user_id, action, target_kind, target_id, reason, changes, request_id)
        VALUES (event_id, current_user_id(),
                CASE to_state WHEN 'suspended' THEN 'tenant.suspended' ELSE 'tenant.restored' END,
                'tenant', tenant, btrim(reason),
                jsonb_strip_nulls(jsonb_build_object(
                    'state', jsonb_build_object('from', from_state, 'to', to_state),
                    'kind', kind, 'approval', approval, 'notices', notices)),
                request);
        RETURN notices;
    END;
    $$;

REVOKE ALL ON FUNCTION console_set_tenant_state(uuid, text, text, text, text, uuid, uuid, uuid)
    FROM PUBLIC;
GRANT EXECUTE ON FUNCTION console_set_tenant_state(uuid, text, text, text, text, uuid, uuid, uuid)
    TO tickevents_app;
