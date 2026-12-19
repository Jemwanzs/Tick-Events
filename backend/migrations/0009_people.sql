-- Inviting people to a workspace, and members who are suspended or have gone.

-- Suspending keeps what a member has; ending takes it away. Only an active member
-- gets in, as before.
ALTER TABLE memberships DROP CONSTRAINT memberships_status_check;
ALTER TABLE memberships
    ADD CONSTRAINT memberships_status_check CHECK (status IN ('active', 'suspended', 'ended')),
    -- Later than created_at for someone who came back.
    ADD COLUMN joined_at       timestamptz NOT NULL DEFAULT now(),
    ADD COLUMN last_active_at  timestamptz,
    ADD COLUMN ended_at        timestamptz,
    -- Who it was, as the workspace knew them when they went. It sees nothing that
    -- they change in their account afterwards.
    ADD COLUMN former_name     text CHECK (char_length(former_name) <= 401),
    ADD COLUMN former_email    text CHECK (char_length(former_email) <= 254),
    ADD CHECK (status = 'ended' OR num_nonnulls(ended_at, former_name, former_email) = 0);

-- The people of the open workspace, for as long as they belong to it.
CREATE POLICY fellow_members ON users FOR SELECT TO tickevents_app
    USING (EXISTS (
        SELECT 1 FROM memberships m
         WHERE m.tenant_id = current_tenant_id()
           AND m.user_id = users.id
           AND m.status IN ('active', 'suspended')
    ));

CREATE TABLE invitations (
    id             uuid        PRIMARY KEY,
    tenant_id      uuid        NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    email          text        NOT NULL CHECK (char_length(email) BETWEEN 3 AND 254),
    -- Whoever sent it last. They must still be allowed to when it is accepted.
    invited_by     uuid        NOT NULL,
    status         text        NOT NULL DEFAULT 'pending' CHECK (status IN ('pending', 'accepted', 'revoked')),
    -- Who accepted it.
    membership_id  uuid,
    sent_at        timestamptz NOT NULL,
    expires_at     timestamptz NOT NULL CHECK (expires_at > sent_at),
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    UNIQUE (tenant_id, id),
    CHECK ((status = 'accepted') = (membership_id IS NOT NULL)),
    FOREIGN KEY (tenant_id, invited_by) REFERENCES memberships (tenant_id, id) ON DELETE RESTRICT,
    FOREIGN KEY (tenant_id, membership_id) REFERENCES memberships (tenant_id, id) ON DELETE RESTRICT
);
-- One open invitation for each address in a workspace.
CREATE UNIQUE INDEX invitations_tenant_id_email_key ON invitations (tenant_id, lower(email))
    WHERE status = 'pending';
CREATE INDEX invitations_invited_by_idx ON invitations (tenant_id, invited_by);
CREATE INDEX invitations_membership_id_idx ON invitations (tenant_id, membership_id);

-- The roles the person will have: a default one, by name, or one of the workspace's own.
CREATE TABLE invitation_roles (
    id             uuid PRIMARY KEY,
    tenant_id      uuid NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    invitation_id  uuid NOT NULL,
    role           text CHECK (role ~ '^[a-z][a-z_]{0,49}$'),
    role_id        uuid,
    CHECK (num_nonnulls(role, role_id) = 1),
    UNIQUE (tenant_id, invitation_id, role),
    UNIQUE (tenant_id, invitation_id, role_id),
    FOREIGN KEY (tenant_id, invitation_id) REFERENCES invitations (tenant_id, id) ON DELETE CASCADE,
    FOREIGN KEY (tenant_id, role_id) REFERENCES roles (tenant_id, id) ON DELETE RESTRICT
);
CREATE INDEX invitation_roles_role_id_idx ON invitation_roles (tenant_id, role_id);

-- What the email's link holds. An invitation can have several, because a repeated
-- job may make another after the first was sent. All go when it is accepted,
-- withdrawn or sent again.
CREATE TABLE invitation_links (
    id             uuid        PRIMARY KEY,
    tenant_id      uuid        NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    invitation_id  uuid        NOT NULL,
    secret_hash    bytea       NOT NULL UNIQUE CHECK (octet_length(secret_hash) = 32),
    created_at     timestamptz NOT NULL DEFAULT now(),
    FOREIGN KEY (tenant_id, invitation_id) REFERENCES invitations (tenant_id, id) ON DELETE CASCADE
);
CREATE INDEX invitation_links_invitation_id_idx ON invitation_links (tenant_id, invitation_id);

ALTER TABLE invitations      ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE invitation_roles ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE invitation_links ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON invitations TO tickevents_app
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());

CREATE POLICY tenant_isolation ON invitation_roles TO tickevents_app
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());

CREATE POLICY tenant_isolation ON invitation_links TO tickevents_app
    USING (tenant_id = current_tenant_id())
    WITH CHECK (tenant_id = current_tenant_id());

-- Only to find out which workspace and invitation a link belongs to, as for the
-- links in 0005.
CREATE POLICY by_secret ON invitation_links FOR SELECT TO tickevents_app
    USING (secret_hash = current_secret());

CREATE OR REPLACE FUNCTION is_permission(name text) RETURNS boolean
    LANGUAGE sql IMMUTABLE PARALLEL SAFE
    RETURN name IN (
        'tenant.settings.update',
        'tenant.roles.read', 'tenant.roles.create', 'tenant.roles.update', 'tenant.roles.assign',
        'tenant.members.read', 'tenant.members.invite', 'tenant.members.suspend', 'tenant.members.revoke');

GRANT UPDATE (joined_at, last_active_at, ended_at, former_name, former_email)
   ON memberships TO tickevents_app;
GRANT SELECT,
      INSERT (id, tenant_id, email, invited_by, sent_at, expires_at),
      UPDATE (invited_by, status, membership_id, sent_at, expires_at, updated_at)
   ON invitations TO tickevents_app;
GRANT SELECT, INSERT ON invitation_roles TO tickevents_app;
GRANT SELECT, DELETE, INSERT (id, tenant_id, invitation_id, secret_hash)
   ON invitation_links TO tickevents_app;
