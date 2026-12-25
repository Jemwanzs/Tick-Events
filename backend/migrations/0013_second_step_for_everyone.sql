-- Every account has two-step sign-in before it creates, joins or uses a workspace
-- (D-288). A workspace no longer chooses it, so its setting goes, and with it the
-- right to change the security settings, which changed nothing else.

-- Grants of the right, in every workspace. Only the owner of the tables may, and
-- only while their isolation does not apply to the owner.
ALTER TABLE role_permissions       NO FORCE ROW LEVEL SECURITY;
ALTER TABLE membership_permissions NO FORCE ROW LEVEL SECURITY;
DELETE FROM role_permissions       WHERE permission = 'tenant.security.update';
DELETE FROM membership_permissions WHERE permission = 'tenant.security.update';
ALTER TABLE role_permissions       FORCE ROW LEVEL SECURITY;
ALTER TABLE membership_permissions FORCE ROW LEVEL SECURITY;

CREATE OR REPLACE FUNCTION is_permission(name text) RETURNS boolean
    LANGUAGE sql IMMUTABLE PARALLEL SAFE
    RETURN name IN (
        'tenant.settings.update',
        'tenant.roles.read', 'tenant.roles.create', 'tenant.roles.update', 'tenant.roles.assign',
        'tenant.members.read', 'tenant.members.invite', 'tenant.members.suspend', 'tenant.members.revoke',
        'tenant.audit.read', 'tenant.security.read');

REVOKE UPDATE (second_step_required) ON tenants FROM tickevents_app;
ALTER TABLE tenants DROP COLUMN second_step_required;
