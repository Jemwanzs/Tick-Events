-- Subscriptions and what a workspace's plan includes (P04-M5 part 2, D-305).
--
-- A subscription puts one workspace on one published plan version for a period. It
-- belongs to the workspace, so it carries tenant_id and the workspace reads its own
-- rows. Staff reach them only through the functions below (ADR 0010): each runs as the
-- owner of the schema, answers only inside a staff transaction, locks the workspace,
-- and in the same transaction writes the change into the workspace's history, without
-- naming anyone, and into the platform's, under the staff member's name. No policy on
-- the table names staff.
--
-- Rows are never deleted: a change of plan ends one row and starts another, so the
-- history of what a workspace was on, and when, stays complete (P005 §18). Nothing
-- here charges, renews or collects anything: billing arrives in P12 (D-151). The
-- statuses past due, grace period, pending renewal, restricted and expired are part
-- of the model, but no path sets them until billing exists, so no simulated payment
-- status can limit a real organizer.

CREATE TABLE tenant_subscriptions (
    id                uuid        PRIMARY KEY,
    tenant_id         uuid        NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    -- Published when it was assigned. A version retired later still describes what
    -- was agreed under it.
    plan_version_id   uuid        NOT NULL REFERENCES plan_versions (id) ON DELETE RESTRICT,
    -- One of the version's priced currencies; none when the version lists no price
    -- (contract terms).
    currency          text        CHECK (currency ~ '^[A-Z]{3}$'),
    status            text        NOT NULL CHECK (status IN (
                                      'trial', 'active', 'pending_renewal', 'past_due',
                                      'grace_period', 'restricted', 'cancelled', 'expired')),
    -- In force from starts_at until ends_at, or without end.
    starts_at         timestamptz NOT NULL,
    trial_ends_at     timestamptz,
    -- Recorded only: nothing renews or charges before billing exists.
    renews_at         timestamptz,
    ends_at           timestamptz,
    -- The subscription it took over from, and when that one was due to end before,
    -- so that cancelling a change before it starts gives the earlier one back as it was.
    replaces          uuid,
    replaced_ends_at  timestamptz,
    -- Raised by each change, so that two people cannot overwrite each other.
    version           integer     NOT NULL DEFAULT 1 CHECK (version > 0),
    created_at        timestamptz NOT NULL,
    updated_at        timestamptz NOT NULL,
    CONSTRAINT tenant_subscriptions_trial CHECK (
        (status = 'trial') <= (trial_ends_at IS NOT NULL)
        AND (trial_ends_at IS NULL OR trial_ends_at >= starts_at)),
    CONSTRAINT tenant_subscriptions_period CHECK (ends_at IS NULL OR ends_at >= starts_at),
    CONSTRAINT tenant_subscriptions_renewal CHECK (renews_at IS NULL OR renews_at > starts_at),
    CONSTRAINT tenant_subscriptions_cancelled CHECK (status <> 'cancelled' OR ends_at IS NOT NULL),
    CONSTRAINT tenant_subscriptions_replaced CHECK (replaces IS NOT NULL OR replaced_ends_at IS NULL),
    UNIQUE (tenant_id, id),
    -- Only a subscription of the same workspace.
    FOREIGN KEY (tenant_id, replaces) REFERENCES tenant_subscriptions (tenant_id, id)
        ON DELETE RESTRICT
);

CREATE INDEX tenant_subscriptions_tenant ON tenant_subscriptions (tenant_id, starts_at DESC);
CREATE INDEX tenant_subscriptions_version ON tenant_subscriptions (plan_version_id);

ALTER TABLE tenant_subscriptions ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

-- The workspace reads its own, and changes none.
CREATE POLICY tenant_isolation ON tenant_subscriptions FOR SELECT TO tickevents_app
    USING (tenant_id = current_tenant_id());
GRANT SELECT ON tenant_subscriptions TO tickevents_app;

-- The functions run as this login, which row-level security binds as well.
CREATE POLICY owner_read ON tenant_subscriptions FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_add ON tenant_subscriptions FOR INSERT TO CURRENT_USER WITH CHECK (true);
CREATE POLICY owner_change ON tenant_subscriptions FOR UPDATE TO CURRENT_USER
    USING (true) WITH CHECK (true);
CREATE POLICY owner_read ON plans FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_read ON plan_versions FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_read ON plan_prices FOR SELECT TO CURRENT_USER USING (true);
CREATE POLICY owner_read ON plan_entitlements FOR SELECT TO CURRENT_USER USING (true);

-- The subscription in force for a workspace at a moment, if any.
CREATE FUNCTION subscription_in_force(tenant uuid, at timestamptz) RETURNS uuid
    LANGUAGE sql STABLE SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT s.id FROM tenant_subscriptions s
         WHERE s.tenant_id = tenant AND s.starts_at <= at
           AND (s.ends_at IS NULL OR s.ends_at > at) AND s.status <> 'expired'
         ORDER BY s.starts_at DESC, s.id DESC
         LIMIT 1;
    END;

-- What a workspace's plan includes at a moment: one row for each entitlement of the
-- version in force, or one row with no key when it includes none, or no row without a
-- subscription in force. The workspace asks for itself; staff for any. This is the
-- only way the application reads plan terms for a workspace (D-305): modules ask the
-- entitlement service, which asks this. It runs as the owner because the workspace
-- may not read plan versions, whose staff notes are not for it; it returns only the
-- published terms a customer agreed to, and the isolation test names it as the one
-- function of its kind.
CREATE FUNCTION workspace_entitlements(tenant uuid, at timestamptz)
    RETURNS TABLE (subscription_id uuid, plan_version_id uuid, reference text,
                   version_number integer, plan_name text, status text,
                   starts_at timestamptz, trial_ends_at timestamptz, ends_at timestamptz,
                   key text, included boolean, quantity integer)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT s.id, v.id, p.reference, v.number, v.name, s.status, s.starts_at,
               s.trial_ends_at, s.ends_at, e.key, e.included, e.quantity
          FROM tenant_subscriptions s
          JOIN plan_versions v ON v.id = s.plan_version_id
          JOIN plans p ON p.id = v.plan_id
          LEFT JOIN plan_entitlements e ON e.plan_version_id = v.id
         WHERE s.id = subscription_in_force(tenant, at)
           AND (tenant = current_tenant_id() OR acting_as_staff())
         ORDER BY e.key;
    END;

-- Every workspace with the subscription in force at a moment and whether a change is
-- scheduled after it, for the register.
CREATE FUNCTION console_subscriptions(at timestamptz)
    RETURNS TABLE (tenant_id uuid, tenant_name text, tenant_status text,
                   subscription_id uuid, reference text, version_number integer,
                   plan_name text, status text, starts_at timestamptz,
                   trial_ends_at timestamptz, ends_at timestamptz, scheduled boolean)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT t.id, t.name, t.status, s.id, p.reference, v.number, v.name, s.status,
               s.starts_at, s.trial_ends_at, s.ends_at,
               EXISTS (SELECT 1 FROM tenant_subscriptions f
                        WHERE f.tenant_id = t.id AND f.starts_at > at
                          AND (f.ends_at IS NULL OR f.ends_at > f.starts_at))
          FROM tenants t
          LEFT JOIN tenant_subscriptions s ON s.id = subscription_in_force(t.id, at)
          LEFT JOIN plan_versions v ON v.id = s.plan_version_id
          LEFT JOIN plans p ON p.id = v.plan_id
         WHERE acting_as_staff()
         ORDER BY t.name, t.id;
    END;

-- Every subscription a workspace has had, newest start first.
CREATE FUNCTION console_tenant_subscriptions(tenant uuid)
    RETURNS TABLE (id uuid, plan_id uuid, plan_version_id uuid, reference text,
                   version_number integer, plan_name text, billing text, currency text,
                   status text, starts_at timestamptz, trial_ends_at timestamptz,
                   renews_at timestamptz, ends_at timestamptz, replaces uuid,
                   version integer, created_at timestamptz)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT s.id, p.id, v.id, p.reference, v.number, v.name, v.billing, s.currency,
               s.status, s.starts_at, s.trial_ends_at, s.renews_at, s.ends_at, s.replaces,
               s.version, s.created_at
          FROM tenant_subscriptions s
          JOIN plan_versions v ON v.id = s.plan_version_id
          JOIN plans p ON p.id = v.plan_id
         WHERE s.tenant_id = tenant AND acting_as_staff()
         ORDER BY s.starts_at DESC, s.id DESC;
    END;

-- Writes one change into both histories: the workspace's, without a name, and the
-- platform's, under the staff member's.
CREATE FUNCTION record_subscription_change(tenant uuid, subscription uuid, action text,
                                           changes jsonb, reason text, event_id uuid,
                                           request uuid)
    RETURNS void
    LANGUAGE sql VOLATILE SET search_path = pg_catalog, public
    BEGIN ATOMIC
        INSERT INTO audit_events
            (id, tenant_id, actor_user_id, action, target_kind, target_id, changes, request_id)
        VALUES (new_id(), tenant, NULL, action, 'subscription', subscription, changes, request);
        INSERT INTO platform_events
            (id, actor_user_id, action, target_kind, target_id, reason, changes, request_id)
        VALUES (event_id, current_user_id(), action, 'tenant', tenant, btrim(reason),
                changes || jsonb_build_object('subscription', subscription), request);
    END;

-- Puts a workspace on a published plan version from `starts`, now or later. What is in
-- force then ends at that moment and is named as replaced. Answers 'done', or why not:
-- 'not_found', 'closed' (the workspace), 'not_published', 'currency' (not one of the
-- version's prices, or one given for a version without prices), 'scheduled' (a change
-- starts later already). NULL outside staff work.
CREATE FUNCTION console_assign_plan(subscription uuid, tenant uuid, plan_version uuid,
                                    currency_code text, starts timestamptz,
                                    renews timestamptz, at timestamptz, reason text,
                                    event_id uuid, request uuid)
    RETURNS text
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        workspace_status text;
        found_version record;
        previous uuid;
        previous_ends timestamptz;
        priced boolean;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        IF reason IS NULL OR btrim(reason) = '' OR char_length(reason) > 1000 THEN
            RAISE EXCEPTION 'a reason is required' USING ERRCODE = 'check_violation';
        END IF;
        IF starts IS NULL OR starts < at OR (renews IS NOT NULL AND renews <= starts) THEN
            RAISE EXCEPTION 'a subscription starts now or later, and renews after it starts'
                USING ERRCODE = 'check_violation';
        END IF;
        SELECT status INTO workspace_status FROM tenants WHERE id = tenant FOR UPDATE;
        IF NOT FOUND THEN
            RETURN 'not_found';
        END IF;
        IF workspace_status = 'closed' THEN
            RETURN 'closed';
        END IF;
        -- Not locked: a version retired at the same moment still describes what was
        -- agreed under it, as every retired version does.
        SELECT v.state, v.number, v.trial_days, p.reference INTO found_version
          FROM plan_versions v JOIN plans p ON p.id = v.plan_id
         WHERE v.id = plan_version;
        IF NOT FOUND OR found_version.state <> 'published' THEN
            RETURN 'not_published';
        END IF;
        SELECT EXISTS (SELECT 1 FROM plan_prices WHERE plan_version_id = plan_version)
          INTO priced;
        IF priced IS DISTINCT FROM (currency_code IS NOT NULL)
           OR (priced AND NOT EXISTS (SELECT 1 FROM plan_prices
                                       WHERE plan_version_id = plan_version
                                         AND currency = currency_code)) THEN
            RETURN 'currency';
        END IF;
        IF EXISTS (SELECT 1 FROM tenant_subscriptions
                    WHERE tenant_id = tenant AND starts_at > at
                      AND (ends_at IS NULL OR ends_at > starts_at)) THEN
            RETURN 'scheduled';
        END IF;
        SELECT id, ends_at INTO previous, previous_ends FROM tenant_subscriptions
         WHERE id = subscription_in_force(tenant, starts) FOR UPDATE;
        IF previous IS NOT NULL THEN
            UPDATE tenant_subscriptions
               SET ends_at = starts, version = version + 1, updated_at = at
             WHERE id = previous;
        END IF;
        INSERT INTO tenant_subscriptions
            (id, tenant_id, plan_version_id, currency, status, starts_at, trial_ends_at,
             renews_at, replaces, replaced_ends_at, created_at, updated_at)
        VALUES (subscription, tenant, plan_version, currency_code,
                CASE WHEN found_version.trial_days > 0 THEN 'trial' ELSE 'active' END,
                starts,
                CASE WHEN found_version.trial_days > 0
                     THEN starts + make_interval(days => found_version.trial_days) END,
                renews, previous, previous_ends, at, at);
        PERFORM record_subscription_change(
            tenant, subscription, 'subscription.assigned',
            jsonb_strip_nulls(jsonb_build_object(
                'plan', found_version.reference, 'version', found_version.number,
                'currency', currency_code, 'startsAt', starts, 'renewsAt', renews,
                'replaces', previous)),
            reason, event_id, request);
        RETURN 'done';
    END;
    $$;

-- Changes one subscription of a workspace, read at `expected`:
--   'extend_trial' adds `days` to a trial, which may last 365 days at most;
--   'end_trial' makes a trial that has started active from now;
--   'cancel' ends it at `ends`, or now. One that has not started never starts, and the
--   one it replaced gets its end back.
-- Answers 'done', or why not: 'not_found', 'stale', 'state' (not allowed in its
-- status or period), 'too_long' (the trial), 'after_end' (later than it ends anyway).
-- NULL outside staff work.
CREATE FUNCTION console_change_subscription(subscription uuid, tenant uuid,
                                            expected integer, change text, days integer,
                                            ends timestamptz, at timestamptz, reason text,
                                            event_id uuid, request uuid)
    RETURNS text
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        held record;
        ending timestamptz;
        details jsonb;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        IF reason IS NULL OR btrim(reason) = '' OR char_length(reason) > 1000 THEN
            RAISE EXCEPTION 'a reason is required' USING ERRCODE = 'check_violation';
        END IF;
        IF change IS NULL OR change NOT IN ('extend_trial', 'end_trial', 'cancel') THEN
            RAISE EXCEPTION 'unknown change to a subscription' USING ERRCODE = 'check_violation';
        END IF;
        PERFORM 1 FROM tenants WHERE id = tenant FOR UPDATE;
        IF NOT FOUND THEN
            RETURN 'not_found';
        END IF;
        SELECT * INTO held FROM tenant_subscriptions
         WHERE id = subscription AND tenant_id = tenant FOR UPDATE;
        IF NOT FOUND THEN
            RETURN 'not_found';
        END IF;
        IF held.version <> expected THEN
            RETURN 'stale';
        END IF;
        -- Ended already, or cancelled before it started: nothing more to change.
        IF held.ends_at IS NOT NULL AND held.ends_at <= at
           OR held.status IN ('cancelled', 'expired') THEN
            RETURN 'state';
        END IF;
        IF change = 'extend_trial' THEN
            IF held.status <> 'trial' OR days IS NULL OR days < 1 THEN
                RETURN 'state';
            END IF;
            IF held.trial_ends_at + make_interval(days => days)
               > held.starts_at + interval '365 days' THEN
                RETURN 'too_long';
            END IF;
            UPDATE tenant_subscriptions
               SET trial_ends_at = trial_ends_at + make_interval(days => days),
                   version = version + 1, updated_at = at
             WHERE id = subscription;
            details := jsonb_build_object(
                'days', days, 'trialEndsAt',
                jsonb_build_object('from', held.trial_ends_at,
                                   'to', held.trial_ends_at + make_interval(days => days)));
        ELSIF change = 'end_trial' THEN
            IF held.status <> 'trial' OR held.starts_at > at THEN
                RETURN 'state';
            END IF;
            UPDATE tenant_subscriptions
               SET status = 'active', trial_ends_at = least(trial_ends_at, at),
                   version = version + 1, updated_at = at
             WHERE id = subscription;
            details := jsonb_build_object(
                'status', jsonb_build_object('from', 'trial', 'to', 'active'));
        ELSE
            IF held.starts_at > at THEN
                -- A change that has not started: it never will.
                ending := held.starts_at;
                UPDATE tenant_subscriptions
                   SET ends_at = held.replaced_ends_at, version = version + 1,
                       updated_at = at
                 WHERE id = held.replaces AND ends_at = held.starts_at;
            ELSE
                ending := coalesce(ends, at);
                IF ending < at THEN
                    RAISE EXCEPTION 'a subscription cannot end in the past'
                        USING ERRCODE = 'check_violation';
                END IF;
                IF held.ends_at IS NOT NULL AND ending > held.ends_at THEN
                    RETURN 'after_end';
                END IF;
            END IF;
            UPDATE tenant_subscriptions
               SET status = 'cancelled', ends_at = ending, version = version + 1,
                   updated_at = at
             WHERE id = subscription;
            details := jsonb_build_object(
                'status', jsonb_build_object('from', held.status, 'to', 'cancelled'),
                'endsAt', ending);
        END IF;
        PERFORM record_subscription_change(
            tenant, subscription,
            CASE change WHEN 'extend_trial' THEN 'subscription.trial_extended'
                        WHEN 'end_trial' THEN 'subscription.trial_ended'
                        ELSE 'subscription.cancelled' END,
            details, reason, event_id, request);
        RETURN 'done';
    END;
    $$;

REVOKE ALL ON FUNCTION subscription_in_force(uuid, timestamptz),
    workspace_entitlements(uuid, timestamptz), console_subscriptions(timestamptz),
    console_tenant_subscriptions(uuid),
    record_subscription_change(uuid, uuid, text, jsonb, text, uuid, uuid),
    console_assign_plan(uuid, uuid, uuid, text, timestamptz, timestamptz, timestamptz, text,
                        uuid, uuid),
    console_change_subscription(uuid, uuid, integer, text, integer, timestamptz, timestamptz,
                                text, uuid, uuid)
    FROM PUBLIC;
GRANT EXECUTE ON FUNCTION workspace_entitlements(uuid, timestamptz),
    console_subscriptions(timestamptz), console_tenant_subscriptions(uuid),
    console_assign_plan(uuid, uuid, uuid, text, timestamptz, timestamptz, timestamptz, text,
                        uuid, uuid),
    console_change_subscription(uuid, uuid, integer, text, integer, timestamptz, timestamptz,
                                text, uuid, uuid)
    TO tickevents_app;
