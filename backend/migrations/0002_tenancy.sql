-- People, workspaces and memberships, kept apart by row-level security.
--
-- Each transaction names who it acts for:
--   app.user_id    the signed-in person
--   app.tenant_id  the workspace, once membership is confirmed
-- Without a setting no row matches. Both end with the transaction.
--
-- Policies are forced, so they bind the table owner too: a later migration that
-- changes rows here sees none unless it deals with that deliberately.

CREATE FUNCTION current_tenant_id() RETURNS uuid
    LANGUAGE sql STABLE PARALLEL SAFE
    RETURN nullif(current_setting('app.tenant_id', true), '')::uuid;

CREATE FUNCTION current_user_id() RETURNS uuid
    LANGUAGE sql STABLE PARALLEL SAFE
    RETURN nullif(current_setting('app.user_id', true), '')::uuid;

-- Not tenant-owned: one person may belong to several workspaces.
CREATE TABLE users (
    id                 uuid        PRIMARY KEY,
    name               text        NOT NULL CHECK (name ~ '\S' AND char_length(name) <= 200),
    email              text        NOT NULL CHECK (char_length(email) BETWEEN 3 AND 254),
    email_verified_at  timestamptz,
    status             text        NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'disabled')),
    created_at         timestamptz NOT NULL DEFAULT now(),
    updated_at         timestamptz NOT NULL DEFAULT now()
);
CREATE UNIQUE INDEX users_email_key ON users (lower(email));

CREATE TABLE tenants (
    id          uuid        PRIMARY KEY,
    name        text        NOT NULL CHECK (name ~ '\S' AND char_length(name) <= 200),
    status      text        NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'suspended')),
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE memberships (
    id          uuid        PRIMARY KEY,
    tenant_id   uuid        NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    user_id     uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    status      text        NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'ended')),
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, user_id),
    -- Lets other tables point at a membership together with its tenant.
    UNIQUE (tenant_id, id)
);
CREATE INDEX memberships_user_id_idx ON memberships (user_id);

-- Role names and their permissions live in code (D-231), not here.
CREATE TABLE membership_roles (
    id             uuid        PRIMARY KEY,
    tenant_id      uuid        NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    membership_id  uuid        NOT NULL,
    role           text        NOT NULL CHECK (role ~ '^[a-z][a-z_]{0,49}$'),
    created_at     timestamptz NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, membership_id, role),
    -- Foreign key checks ignore row-level security, so the tenant is part of the key.
    FOREIGN KEY (tenant_id, membership_id) REFERENCES memberships (tenant_id, id) ON DELETE CASCADE
);

ALTER TABLE users            ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE tenants          ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE memberships      ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE membership_roles ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY own_row ON users TO tickevents_app
    USING (id = current_user_id())
    WITH CHECK (id = current_user_id());

CREATE POLICY tenant_isolation ON tenants TO tickevents_app
    USING (id = current_tenant_id())
    WITH CHECK (id = current_tenant_id());

CREATE POLICY tenant_isolation ON memberships TO tickevents_app
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());

CREATE POLICY tenant_isolation ON membership_roles TO tickevents_app
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());

-- A person may list their own workspaces, but only while none is open.
-- Otherwise their other memberships would appear among this workspace's rows.
CREATE POLICY own_memberships ON memberships FOR SELECT TO tickevents_app
    USING (current_tenant_id() IS NULL AND user_id = current_user_id());

CREATE POLICY own_tenants ON tenants FOR SELECT TO tickevents_app
    USING (
        current_tenant_id() IS NULL
        AND EXISTS (
            SELECT 1 FROM memberships m
             WHERE m.tenant_id = tenants.id
               AND m.user_id = current_user_id()
               AND m.status = 'active'
        )
    );

-- Only what this step uses. Keys and tenant_id can never be updated. Registration
-- and workspace creation add their own rights with their own milestones.
GRANT SELECT ON users TO tickevents_app;
GRANT SELECT, UPDATE (name, updated_at) ON tenants TO tickevents_app;
GRANT SELECT, INSERT, UPDATE (status, updated_at) ON memberships TO tickevents_app;
GRANT SELECT, INSERT, DELETE ON membership_roles TO tickevents_app;
