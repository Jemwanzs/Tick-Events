-- The tenant register and Organizer 360, part 1 (P04-M3, D-198).
--
-- Staff reach workspace data only through these functions (ADR 0010, D-188). Each one
-- runs as the owner of the schema, answers only inside a staff transaction, returns
-- named columns and masks addresses. The full address of an owner comes from one
-- function alone, which records the reveal itself. No policy on a tenant table names
-- staff. The Rust layer checks the permission; the database checks the transaction.

-- The functions run as this login, which row-level security binds as well.
CREATE POLICY owner_read ON tenants FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_read ON memberships FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_read ON membership_roles FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_read ON invitations FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_read ON users FOR SELECT TO CURRENT_USER USING (true);

-- "a•••@example.com": enough to tell two people apart, not enough to write to them.
CREATE FUNCTION masked_email(address text) RETURNS text
    LANGUAGE sql IMMUTABLE STRICT SET search_path = pg_catalog, public
    RETURN left(address, 1) || '•••@' || split_part(address, '@', 2);

-- Every workspace, with its first active owner. Filtering, sorting and pages are the
-- caller's: what comes back is masked whatever it asks.
CREATE FUNCTION console_tenants()
    RETURNS TABLE (id uuid, name text, status text, created_at timestamptz,
                   last_active_at timestamptz, members bigint, owner_name text,
                   owner_email text)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT t.id, t.name, t.status, t.created_at,
               (SELECT max(m.last_active_at) FROM memberships m WHERE m.tenant_id = t.id),
               (SELECT count(*) FROM memberships m
                 WHERE m.tenant_id = t.id AND m.status = 'active'),
               o.name, masked_email(o.email)
          FROM tenants t
          LEFT JOIN LATERAL (
              SELECT coalesce(person_name(u.display_name, u.first_name, u.last_name), '')
                         AS name,
                     u.email
                FROM memberships m
                JOIN membership_roles r ON r.tenant_id = m.tenant_id AND r.membership_id = m.id
                JOIN users u ON u.id = m.user_id
               WHERE m.tenant_id = t.id AND m.status = 'active' AND r.role = 'owner'
               ORDER BY m.joined_at, m.id
               LIMIT 1) o ON true
         WHERE acting_as_staff();
    END;

-- Who belongs to one workspace, counted, for Organizer 360.
CREATE FUNCTION console_tenant_people(tenant uuid)
    RETURNS TABLE (active bigint, suspended bigint, owners bigint, administrators bigint,
                   invitations bigint)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT count(*) FILTER (WHERE m.status = 'active'),
               count(*) FILTER (WHERE m.status = 'suspended'),
               count(*) FILTER (WHERE m.status = 'active' AND EXISTS (
                   SELECT 1 FROM membership_roles r
                    WHERE r.tenant_id = m.tenant_id AND r.membership_id = m.id
                      AND r.role = 'owner')),
               count(*) FILTER (WHERE m.status = 'active' AND EXISTS (
                   SELECT 1 FROM membership_roles r
                    WHERE r.tenant_id = m.tenant_id AND r.membership_id = m.id
                      AND r.role = 'administrator')),
               (SELECT count(*) FROM invitations i
                 WHERE i.tenant_id = tenant AND i.status = 'pending' AND i.expires_at > now())
          FROM memberships m
         WHERE m.tenant_id = tenant
        -- An aggregate always answers with one row; outside staff work, with none.
        HAVING acting_as_staff();
    END;

-- The active owners of one workspace, addresses masked.
CREATE FUNCTION console_tenant_owners(tenant uuid)
    RETURNS TABLE (user_id uuid, name text, email text, since timestamptz)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT u.id, coalesce(person_name(u.display_name, u.first_name, u.last_name), ''),
               masked_email(u.email), m.joined_at
          FROM memberships m
          JOIN membership_roles r ON r.tenant_id = m.tenant_id AND r.membership_id = m.id
          JOIN users u ON u.id = m.user_id
         WHERE m.tenant_id = tenant AND m.status = 'active' AND r.role = 'owner'
           AND acting_as_staff()
         ORDER BY m.joined_at, m.id;
    END;

-- The full address of one active owner, with a reason. The record is written here, in
-- the same transaction, so no address leaves without one. Nothing if it is not an
-- active owner of that workspace.
CREATE FUNCTION console_reveal_owner_email(tenant uuid, owner uuid, reason text,
                                           event_id uuid, request uuid)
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
        SELECT u.email INTO address
          FROM memberships m
          JOIN membership_roles r ON r.tenant_id = m.tenant_id AND r.membership_id = m.id
          JOIN users u ON u.id = m.user_id
         WHERE m.tenant_id = tenant AND m.user_id = owner AND m.status = 'active'
           AND r.role = 'owner';
        IF address IS NULL THEN
            RETURN NULL;
        END IF;
        INSERT INTO platform_events
            (id, actor_user_id, action, target_kind, target_id, reason, changes, request_id)
        VALUES (event_id, current_user_id(), 'tenant.contact_revealed', 'tenant', tenant,
                btrim(reason), jsonb_build_object('owner', owner), request);
        RETURN address;
    END;
    $$;

REVOKE ALL ON FUNCTION console_tenants(), console_tenant_people(uuid),
    console_tenant_owners(uuid), console_reveal_owner_email(uuid, uuid, text, uuid, uuid)
    FROM PUBLIC;
GRANT EXECUTE ON FUNCTION console_tenants(), console_tenant_people(uuid),
    console_tenant_owners(uuid), console_reveal_owner_email(uuid, uuid, text, uuid, uuid)
    TO tickevents_app;
