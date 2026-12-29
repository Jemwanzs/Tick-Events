-- Feature flags (P04-M5 part 3, P005 §17, D-150, D-321).
--
-- A flag says whether a feature is switched on: check 4 of the six in D-150, after the
-- person, the workspace's state and the market, and before the plan and the person's
-- permission. It can only switch a feature off or limit who has it; it never grants a
-- permission and never skips a security control, because the other five checks still
-- apply. An unknown flag is off.
--
-- One flag has a general setting, on or off, for every workspace that no rule names,
-- and rules for a plan, a country or one workspace, each on or off from a moment. The
-- order is fixed (D-150): a flag that is stopped is off for everyone; then the rule for
-- the workspace, the plan, the country and the general setting, in that order. There
-- is at most one rule for each target, so no two rules can disagree at one level.
--
-- Flags and their plan and country rules are platform records. Every transaction may
-- read them, as with platform settings, so that a module can ask inside a workspace's
-- own transaction; they hold no reason or staff note, which stay in platform history.
-- A rule for one workspace belongs to that workspace: it carries tenant_id, the
-- workspace reads its own, and staff change it only through the functions below
-- (ADR 0010), which write the change into both histories in the same transaction. So
-- no workspace learns which others are in a pilot.

CREATE TABLE feature_flags (
    id          uuid        PRIMARY KEY,
    -- Lowercase words joined by underscores, in dotted parts: `checkout.walk_in`.
    key         text        NOT NULL UNIQUE CHECK (
                                key ~ '^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)*$'
                                AND char_length(key) BETWEEN 2 AND 60),
    -- What the feature is. Any transaction may read it, so it says nothing confidential.
    description text        NOT NULL CHECK (
                                btrim(description) <> '' AND char_length(description) <= 500),
    -- The general setting: what every workspace gets that no rule names.
    enabled     boolean     NOT NULL DEFAULT false,
    -- `stopped` is off for everyone, whatever the rules say, until resumed. `retired`
    -- is off for good; the key stays taken so that its history keeps its meaning.
    status      text        NOT NULL DEFAULT 'active'
                            CHECK (status IN ('active', 'stopped', 'retired')),
    -- Raised by each change, so that two people cannot overwrite each other.
    version     integer     NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at  timestamptz NOT NULL,
    updated_by  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    updated_at  timestamptz NOT NULL
);

-- A rule for every workspace on one plan, or in one country.
CREATE TABLE feature_flag_rules (
    id             uuid        PRIMARY KEY,
    flag_id        uuid        NOT NULL REFERENCES feature_flags (id) ON DELETE RESTRICT,
    target         text        NOT NULL CHECK (target IN ('plan', 'country')),
    -- A plan's lasting reference, so that the rule holds for each of its versions.
    plan_reference text        REFERENCES plans (reference) ON DELETE RESTRICT,
    -- A country in the market register (D-294).
    country        text        REFERENCES markets (country) ON DELETE RESTRICT,
    enabled        boolean     NOT NULL,
    -- The rule applies from this moment.
    effective_from timestamptz NOT NULL,
    created_by     uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at     timestamptz NOT NULL,
    CONSTRAINT feature_flag_rules_target CHECK (
        (target = 'plan') = (plan_reference IS NOT NULL)
        AND (target = 'country') = (country IS NOT NULL)),
    -- One rule for each target.
    UNIQUE (flag_id, plan_reference),
    UNIQUE (flag_id, country)
);

CREATE INDEX feature_flag_rules_flag ON feature_flag_rules (flag_id);

-- A rule for one workspace: an internal test or a pilot.
CREATE TABLE workspace_feature_rules (
    id             uuid        PRIMARY KEY,
    tenant_id      uuid        NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    flag_id        uuid        NOT NULL REFERENCES feature_flags (id) ON DELETE RESTRICT,
    enabled        boolean     NOT NULL,
    effective_from timestamptz NOT NULL,
    created_at     timestamptz NOT NULL,
    -- One rule for each workspace.
    UNIQUE (flag_id, tenant_id)
);

CREATE INDEX workspace_feature_rules_tenant ON workspace_feature_rules (tenant_id);

-- A retired flag changes no more, and nothing moves it back.
CREATE FUNCTION keep_retired_feature_flags() RETURNS trigger
    LANGUAGE plpgsql SET search_path = pg_catalog, public
AS $$
BEGIN
    IF OLD.status = 'retired' THEN
        RAISE EXCEPTION 'a retired feature flag cannot change' USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.key <> OLD.key THEN
        RAISE EXCEPTION 'a feature flag keeps its key' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER feature_flags_keep_retired
    BEFORE UPDATE ON feature_flags
    FOR EACH ROW EXECUTE FUNCTION keep_retired_feature_flags();

ALTER TABLE feature_flags           ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE feature_flag_rules      ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE workspace_feature_rules ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

-- Every transaction reads flags and their plan and country rules; staff change them, and
-- each row names whoever wrote it. A new flag starts active and off for everyone.
CREATE POLICY everyone_read ON feature_flags FOR SELECT TO tickevents_app USING (true);
CREATE POLICY staff_add ON feature_flags FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND created_by = current_user_id()
                AND updated_by = current_user_id() AND status = 'active' AND NOT enabled);
CREATE POLICY staff_change ON feature_flags FOR UPDATE TO tickevents_app
    USING (acting_as_staff()) WITH CHECK (acting_as_staff() AND updated_by = current_user_id());

CREATE POLICY everyone_read ON feature_flag_rules FOR SELECT TO tickevents_app USING (true);
CREATE POLICY staff_add ON feature_flag_rules FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND created_by = current_user_id());
CREATE POLICY staff_remove ON feature_flag_rules FOR DELETE TO tickevents_app
    USING (acting_as_staff());

GRANT SELECT, INSERT (id, key, description, created_by, created_at, updated_by, updated_at),
      UPDATE (description, enabled, status, version, updated_by, updated_at)
   ON feature_flags TO tickevents_app;
GRANT SELECT,
      INSERT (id, flag_id, target, plan_reference, country, enabled, effective_from,
              created_by, created_at),
      DELETE
   ON feature_flag_rules TO tickevents_app;

-- The workspace reads its own rules, and changes none.
CREATE POLICY tenant_isolation ON workspace_feature_rules FOR SELECT TO tickevents_app
    USING (tenant_id = current_tenant_id());
GRANT SELECT ON workspace_feature_rules TO tickevents_app;

-- The functions run as this login, which row-level security binds as well.
CREATE POLICY owner_read ON workspace_feature_rules FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_add ON workspace_feature_rules FOR INSERT TO CURRENT_USER WITH CHECK (true);
CREATE POLICY owner_remove ON workspace_feature_rules FOR DELETE TO CURRENT_USER USING (true);
CREATE POLICY owner_read ON feature_flags FOR SELECT TO CURRENT_USER USING (true);

-- Rules for single workspaces, with each workspace's name and state: one flag's, or
-- every flag's when none is given.
CREATE FUNCTION console_workspace_feature_rules(flag uuid)
    RETURNS TABLE (id uuid, flag_id uuid, tenant_id uuid, tenant_name text,
                   tenant_status text, enabled boolean, effective_from timestamptz,
                   created_at timestamptz)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT r.id, r.flag_id, t.id, t.name, t.status, r.enabled, r.effective_from,
               r.created_at
          FROM workspace_feature_rules r
          JOIN tenants t ON t.id = r.tenant_id
         WHERE (flag IS NULL OR r.flag_id = flag) AND acting_as_staff()
         ORDER BY t.name, t.id;
    END;

-- Writes one change into both histories, at the application's moment: the workspace's,
-- without a name, and the platform's, under the staff member's, against the flag.
CREATE FUNCTION record_workspace_feature_change(tenant uuid, flag uuid, action text,
                                                changes jsonb, reason text, at timestamptz,
                                                event_id uuid, request uuid)
    RETURNS void
    LANGUAGE sql VOLATILE SET search_path = pg_catalog, public
    BEGIN ATOMIC
        INSERT INTO audit_events
            (id, tenant_id, actor_user_id, action, target_kind, target_id, changes, request_id,
             occurred_at)
        VALUES (new_id(), tenant, NULL, action, 'feature', flag, changes, request, at);
        INSERT INTO platform_events
            (id, actor_user_id, action, target_kind, target_id, reason, changes, request_id,
             occurred_at)
        VALUES (event_id, current_user_id(), action, 'feature', flag, btrim(reason),
                changes || jsonb_build_object('tenant', tenant), request, at);
    END;

-- Adds a rule for one workspace from `effective`, now or later. Answers 'done', or why
-- not: 'not_found' (the flag or the workspace), 'retired' (the flag), 'closed' (the
-- workspace), 'exists' (a rule for this workspace already). NULL outside staff work.
CREATE FUNCTION console_add_workspace_feature_rule(rule uuid, tenant uuid, flag uuid,
                                                   is_on boolean, effective timestamptz,
                                                   at timestamptz, reason text,
                                                   event_id uuid, request uuid)
    RETURNS text
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        flag_key text;
        flag_status text;
        workspace_status text;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        IF reason IS NULL OR btrim(reason) = '' OR char_length(reason) > 1000 THEN
            RAISE EXCEPTION 'a reason is required' USING ERRCODE = 'check_violation';
        END IF;
        IF is_on IS NULL OR effective IS NULL OR effective < at THEN
            RAISE EXCEPTION 'a rule is on or off, from now or later'
                USING ERRCODE = 'check_violation';
        END IF;
        SELECT f.key, f.status INTO flag_key, flag_status FROM feature_flags f WHERE f.id = flag;
        SELECT t.status INTO workspace_status FROM tenants t WHERE t.id = tenant FOR UPDATE;
        IF flag_key IS NULL OR workspace_status IS NULL THEN
            RETURN 'not_found';
        END IF;
        IF flag_status = 'retired' THEN
            RETURN 'retired';
        END IF;
        IF workspace_status = 'closed' THEN
            RETURN 'closed';
        END IF;
        IF EXISTS (SELECT 1 FROM workspace_feature_rules r
                    WHERE r.flag_id = flag AND r.tenant_id = tenant) THEN
            RETURN 'exists';
        END IF;
        INSERT INTO workspace_feature_rules (id, tenant_id, flag_id, enabled, effective_from,
                                             created_at)
        VALUES (rule, tenant, flag, is_on, effective, at);
        PERFORM record_workspace_feature_change(
            tenant, flag, 'feature.workspace_rule_added',
            jsonb_build_object('key', flag_key, 'rule', rule, 'enabled', is_on,
                               'effectiveFrom', effective),
            reason, at, event_id, request);
        RETURN 'done';
    END
    $$;

-- Removes one workspace's rule; the workspace then follows the plan, country and
-- general setting again. Answers 'done', 'not_found' or 'retired'. NULL outside staff
-- work.
CREATE FUNCTION console_remove_workspace_feature_rule(rule uuid, flag uuid, at timestamptz,
                                                      reason text, event_id uuid,
                                                      request uuid)
    RETURNS text
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        flag_key text;
        flag_status text;
        held record;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        IF reason IS NULL OR btrim(reason) = '' OR char_length(reason) > 1000 THEN
            RAISE EXCEPTION 'a reason is required' USING ERRCODE = 'check_violation';
        END IF;
        SELECT f.key, f.status INTO flag_key, flag_status FROM feature_flags f WHERE f.id = flag;
        IF flag_key IS NULL THEN
            RETURN 'not_found';
        END IF;
        IF flag_status = 'retired' THEN
            RETURN 'retired';
        END IF;
        DELETE FROM workspace_feature_rules r
         WHERE r.id = rule AND r.flag_id = flag
        RETURNING r.tenant_id, r.enabled, r.effective_from INTO held;
        IF NOT FOUND THEN
            RETURN 'not_found';
        END IF;
        PERFORM record_workspace_feature_change(
            held.tenant_id, flag, 'feature.workspace_rule_removed',
            jsonb_build_object('key', flag_key, 'rule', rule, 'enabled', held.enabled,
                               'effectiveFrom', held.effective_from),
            reason, at, event_id, request);
        RETURN 'done';
    END
    $$;

REVOKE ALL ON FUNCTION console_workspace_feature_rules(uuid),
                       record_workspace_feature_change(uuid, uuid, text, jsonb, text,
                                                       timestamptz, uuid, uuid),
                       console_add_workspace_feature_rule(uuid, uuid, uuid, boolean, timestamptz,
                                                          timestamptz, text, uuid, uuid),
                       console_remove_workspace_feature_rule(uuid, uuid, timestamptz, text,
                                                             uuid, uuid)
    FROM PUBLIC;
GRANT EXECUTE ON FUNCTION console_workspace_feature_rules(uuid),
                          console_add_workspace_feature_rule(uuid, uuid, uuid, boolean,
                                                             timestamptz, timestamptz, text,
                                                             uuid, uuid),
                          console_remove_workspace_feature_rule(uuid, uuid, timestamptz, text,
                                                                uuid, uuid)
    TO tickevents_app;
