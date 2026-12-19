-- Handing over a workspace, archiving and closing it, and its security settings.

-- An owner offers, a member accepts. Both have to act, so nobody is made an owner
-- unasked and nobody takes a workspace.
CREATE TABLE ownership_offers (
    id                  uuid        PRIMARY KEY,
    tenant_id           uuid        NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    from_membership_id  uuid        NOT NULL,
    to_membership_id    uuid        NOT NULL CHECK (to_membership_id <> from_membership_id),
    -- Whether the one who offers remains an owner too.
    stays               boolean     NOT NULL,
    status              text        NOT NULL DEFAULT 'pending'
                                    CHECK (status IN ('pending', 'accepted', 'declined', 'withdrawn')),
    expires_at          timestamptz NOT NULL,
    created_at          timestamptz NOT NULL DEFAULT now(),
    updated_at          timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (tenant_id, from_membership_id) REFERENCES memberships (tenant_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (tenant_id, to_membership_id) REFERENCES memberships (tenant_id, id) ON DELETE RESTRICT
);
CREATE UNIQUE INDEX ownership_offers_tenant_id_key ON ownership_offers (tenant_id) WHERE status = 'pending';
CREATE INDEX ownership_offers_from_membership_id_idx ON ownership_offers (tenant_id, from_membership_id);
CREATE INDEX ownership_offers_to_membership_id_idx ON ownership_offers (tenant_id, to_membership_id);

ALTER TABLE ownership_offers ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON ownership_offers TO tickevents_app
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());

-- Members without two-step sign-in do not get in while this is on.
ALTER TABLE tenants ADD COLUMN second_step_required boolean NOT NULL DEFAULT false;

-- Set when an administrator signs a member out. A session that proved who they are
-- before this moment no longer opens the workspace, until it does so again.
ALTER TABLE memberships ADD COLUMN signed_out_at timestamptz;

-- Whether someone has two-step sign-in, for the people who run their workspace. They
-- must not reach user_factors, which holds the secret.
ALTER TABLE users ADD COLUMN has_second_step boolean NOT NULL DEFAULT false;

CREATE FUNCTION note_second_step() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    UPDATE users SET has_second_step = (TG_OP <> 'DELETE' AND NEW.enabled_at IS NOT NULL)
     WHERE id = coalesce(NEW.user_id, OLD.user_id);
    RETURN NULL;
END $$;
CREATE TRIGGER user_factors_noted AFTER INSERT OR DELETE OR UPDATE OF enabled_at ON user_factors
    FOR EACH ROW EXECUTE FUNCTION note_second_step();

-- Fills in those who have it already. Without this the policies hide every row from
-- the migration as well. The whole migration is one transaction.
ALTER TABLE users        NO FORCE ROW LEVEL SECURITY;
ALTER TABLE user_factors NO FORCE ROW LEVEL SECURITY;
UPDATE users SET has_second_step = true
 WHERE id IN (SELECT user_id FROM user_factors WHERE enabled_at IS NOT NULL);
ALTER TABLE users        FORCE ROW LEVEL SECURITY;
ALTER TABLE user_factors FORCE ROW LEVEL SECURITY;

-- The moves between states (D-142) as before, and which of them belong to the owner.
-- The rest are for staff, who use another login (P04): the application cannot open a
-- draft or lift a suspension, whatever its code says.
CREATE OR REPLACE FUNCTION check_tenant_status() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.status = OLD.status THEN
        RETURN NEW;
    END IF;
    IF (OLD.status, NEW.status) NOT IN (
        ('draft', 'pending_verification'), ('draft', 'active'), ('draft', 'closed'),
        ('pending_verification', 'active'), ('pending_verification', 'draft'), ('pending_verification', 'closed'),
        ('active', 'restricted'), ('active', 'suspended'), ('active', 'archived'), ('active', 'closed'),
        ('restricted', 'active'), ('restricted', 'suspended'),
        ('suspended', 'active'), ('suspended', 'restricted'), ('suspended', 'closed'),
        ('archived', 'active'), ('archived', 'closed')
    ) THEN
        RAISE EXCEPTION 'A workspace cannot go from % to %', OLD.status, NEW.status
            USING ERRCODE = 'check_violation';
    END IF;
    IF current_user = 'tickevents_app' AND (OLD.status, NEW.status) NOT IN (
        ('active', 'archived'), ('archived', 'active'),
        ('draft', 'closed'), ('pending_verification', 'closed'), ('active', 'closed'), ('archived', 'closed')
    ) THEN
        RAISE EXCEPTION 'Only staff can move a workspace from % to %', OLD.status, NEW.status
            USING ERRCODE = 'insufficient_privilege';
    END IF;
    RETURN NEW;
END $$;

-- What the open workspace calls someone. After they left: as it last knew them.
CREATE FUNCTION member_name(m memberships, u users) RETURNS text
    LANGUAGE sql STABLE PARALLEL SAFE
    RETURN CASE m.status WHEN 'ended' THEN m.former_name
                ELSE nullif(coalesce(u.display_name, concat_ws(' ', u.first_name, u.last_name)), '') END;

CREATE OR REPLACE FUNCTION is_permission(name text) RETURNS boolean
    LANGUAGE sql IMMUTABLE PARALLEL SAFE
    RETURN name IN (
        'tenant.settings.update',
        'tenant.roles.read', 'tenant.roles.create', 'tenant.roles.update', 'tenant.roles.assign',
        'tenant.members.read', 'tenant.members.invite', 'tenant.members.suspend', 'tenant.members.revoke',
        'tenant.audit.read', 'tenant.security.read', 'tenant.security.update');

GRANT UPDATE (status, second_step_required) ON tenants TO tickevents_app;
GRANT UPDATE (signed_out_at) ON memberships TO tickevents_app;
GRANT UPDATE (has_second_step) ON users TO tickevents_app;
GRANT SELECT,
      INSERT (id, tenant_id, from_membership_id, to_membership_id, stays, expires_at),
      UPDATE (status, updated_at)
   ON ownership_offers TO tickevents_app;
