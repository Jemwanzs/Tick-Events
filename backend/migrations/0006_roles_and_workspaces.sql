-- Workspace states, roles an organizer defines, and rights given to one member.

-- States (D-142). Which moves are allowed is decided here, so that no code path
-- can skip it. The application has no right to change a state yet.
ALTER TABLE tenants DROP CONSTRAINT tenants_status_check;
ALTER TABLE tenants ADD CONSTRAINT tenants_status_check CHECK (status IN (
    'draft', 'pending_verification', 'active', 'restricted', 'suspended', 'archived', 'closed'));
ALTER TABLE tenants ALTER COLUMN status SET DEFAULT 'draft';
-- Sent back with a change, so that nobody overwrites a newer one unseen.
ALTER TABLE tenants ADD COLUMN version integer NOT NULL DEFAULT 1;

CREATE FUNCTION check_tenant_status() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.status <> OLD.status AND (OLD.status, NEW.status) NOT IN (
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
    RETURN NEW;
END $$;
CREATE TRIGGER tenants_status BEFORE UPDATE OF status ON tenants
    FOR EACH ROW EXECUTE FUNCTION check_tenant_status();

-- Every permission that code checks. A test compares this list with the code; a
-- later migration replaces the function when a feature adds its permissions.
CREATE FUNCTION is_permission(name text) RETURNS boolean
    LANGUAGE sql IMMUTABLE PARALLEL SAFE
    RETURN name IN (
        'tenant.settings.update',
        'tenant.roles.read', 'tenant.roles.create', 'tenant.roles.update', 'tenant.roles.assign');

-- Roles an organizer defines (D-138). The default ones live in code.
CREATE TABLE roles (
    id           uuid        PRIMARY KEY,
    tenant_id    uuid        NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    name         text        NOT NULL CHECK (name ~ '\S' AND char_length(name) <= 60),
    description  text        NOT NULL DEFAULT '' CHECK (char_length(description) <= 300),
    -- An archived role grants nothing.
    status       text        NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'archived')),
    version      integer     NOT NULL DEFAULT 1,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id)
);
CREATE UNIQUE INDEX roles_tenant_id_name_key ON roles (tenant_id, lower(name));

CREATE TABLE role_permissions (
    tenant_id   uuid NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    role_id     uuid NOT NULL,
    permission  text NOT NULL CHECK (is_permission(permission)),
    PRIMARY KEY (tenant_id, role_id, permission),
    FOREIGN KEY (tenant_id, role_id) REFERENCES roles (tenant_id, id) ON DELETE CASCADE
);

-- A member's role is a default one, by name, or one of the workspace's own.
ALTER TABLE membership_roles
    ALTER COLUMN role DROP NOT NULL,
    ADD COLUMN role_id uuid,
    ADD COLUMN expires_at timestamptz,
    ADD CHECK (num_nonnulls(role, role_id) = 1),
    ADD UNIQUE (tenant_id, membership_id, role_id),
    ADD FOREIGN KEY (tenant_id, role_id) REFERENCES roles (tenant_id, id) ON DELETE RESTRICT;
CREATE INDEX membership_roles_role_id_idx ON membership_roles (role_id);

-- One right given to one member without a role, such as approving (D-029).
CREATE TABLE membership_permissions (
    tenant_id      uuid        NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    membership_id  uuid        NOT NULL,
    permission     text        NOT NULL CHECK (is_permission(permission)),
    expires_at     timestamptz,
    created_at     timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, membership_id, permission),
    FOREIGN KEY (tenant_id, membership_id) REFERENCES memberships (tenant_id, id) ON DELETE CASCADE
);

-- Covers the roles and rights of the membership together.
ALTER TABLE memberships ADD COLUMN access_version integer NOT NULL DEFAULT 1;

ALTER TABLE roles                  ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE role_permissions       ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE membership_permissions ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON roles TO tickevents_app
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());

CREATE POLICY tenant_isolation ON role_permissions TO tickevents_app
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());

CREATE POLICY tenant_isolation ON membership_permissions TO tickevents_app
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());

-- The list of one's own workspaces names one's roles in each. As with
-- own_memberships, only while no workspace is open.
CREATE POLICY own_roles ON membership_roles FOR SELECT TO tickevents_app
    USING (
        current_tenant_id() IS NULL
        AND EXISTS (
            SELECT 1 FROM memberships m
             WHERE m.id = membership_roles.membership_id
               AND m.user_id = current_user_id()
               AND m.status = 'active'
        )
    );

CREATE POLICY own_roles ON roles FOR SELECT TO tickevents_app
    USING (
        current_tenant_id() IS NULL
        AND EXISTS (SELECT 1 FROM membership_roles r WHERE r.role_id = roles.id)
    );

-- A new workspace always starts in the default state.
GRANT INSERT (id, name), UPDATE (version) ON tenants TO tickevents_app;
GRANT UPDATE (access_version) ON memberships TO tickevents_app;
GRANT SELECT, INSERT, UPDATE (name, description, status, version, updated_at) ON roles TO tickevents_app;
GRANT SELECT, INSERT, DELETE ON role_permissions, membership_permissions TO tickevents_app;
