-- Discounts and commercial overrides (P04-M5 part 4b, P005 §19, D-324).
--
-- A discount takes a percentage or a fixed amount off a plan's subscription or off the
-- fee on a ticket, for one plan, one country or one workspace, from a moment until an
-- end or without one. Every discount waits for a second person (D-147 lists commercial
-- overrides above a set limit, and no limit has been set, so none is below it): it is
-- added pending with a request in the approval engine, and it applies only once the
-- approved request is carried out. Its terms never change afterwards; the database
-- refuses it, as it does for published plan versions. Staff may end one early, which
-- only brings its end forward. Rows are never deleted.
--
-- The register is the platform's: a discount for a plan or a country belongs to no
-- workspace. One for a single workspace names it in its own table, which carries
-- tenant_id: the workspace reads its own rows, and staff reach them only through the
-- functions below (ADR 0010), as with workspace rules for feature flags. So no
-- workspace learns which others have a discount.
--
-- Nothing here charges anyone. The calculator applies approved discounts to quotes;
-- billing (P12) and fees on orders (P09) will apply them to their own records, and
-- never rewrite an invoice or a settled transaction (P005 §19).

CREATE TABLE commercial_adjustments (
    id             uuid        PRIMARY KEY,
    -- How staff and later invoices refer to it, such as LAUNCH-2027. Never reused.
    reference      text        NOT NULL UNIQUE CHECK (reference ~ '^[A-Z0-9][A-Z0-9-]{1,39}$'),
    description    text        NOT NULL CHECK (
                                   btrim(description) <> '' AND char_length(description) <= 500),
    -- What it takes off: the subscription, or the whole fee on one ticket.
    applies        text        NOT NULL CHECK (applies IN ('subscription', 'ticket_fee')),
    -- A percentage of what is left, in basis points (D-149), or a fixed amount in minor
    -- units of `currency`.
    basis_points   integer     CHECK (basis_points BETWEEN 1 AND 10000),
    amount         bigint      CHECK (amount BETWEEN 1 AND 9007199254740991),
    -- ISO 4217, checked in code. Required with an amount; with a percentage, it limits
    -- the discount to prices in that currency.
    currency       text        CHECK (currency ~ '^[A-Z]{3}$'),
    -- The order of the calculator: the highest first; ties go by reference.
    priority       integer     NOT NULL CHECK (priority BETWEEN 0 AND 1000),
    -- Whether it may be taken together with others that stack as well.
    stacks         boolean     NOT NULL,
    -- Who it is for: a plan, by its lasting reference; a country in the market
    -- register; or one workspace, named in workspace_commercial_adjustments. A plan may
    -- be combined with either of the others.
    plan_reference text        REFERENCES plans (reference) ON DELETE RESTRICT,
    country        text        REFERENCES markets (country) ON DELETE RESTRICT,
    for_workspace  boolean     NOT NULL,
    -- In force from the later of starts_at and approval, until ends_at.
    starts_at      timestamptz NOT NULL,
    ends_at        timestamptz,
    -- How many times it may be used, recorded for the modules that apply it to orders
    -- and invoices (P09, P12). Quotes use nothing up.
    uses_limit     integer     CHECK (uses_limit BETWEEN 1 AND 1000000),
    reason         text        NOT NULL CHECK (
                                   btrim(reason) <> '' AND char_length(reason) <= 1000),
    status         text        NOT NULL DEFAULT 'pending'
                               CHECK (status IN ('pending', 'approved', 'ended')),
    -- The request that was approved and carried out.
    approval_id    uuid        REFERENCES approval_requests (id) ON DELETE RESTRICT,
    approved_at    timestamptz,
    ended_by       uuid        REFERENCES users (id) ON DELETE RESTRICT,
    ended_at       timestamptz,
    -- Raised by each change, so that two people cannot overwrite each other and an
    -- approval covers exactly what was asked.
    version        integer     NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by     uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at     timestamptz NOT NULL,
    updated_by     uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    updated_at     timestamptz NOT NULL,
    CONSTRAINT commercial_adjustments_value CHECK (
        (basis_points IS NULL) <> (amount IS NULL)
        AND (amount IS NULL OR currency IS NOT NULL)),
    CONSTRAINT commercial_adjustments_target CHECK (
        (plan_reference IS NOT NULL OR country IS NOT NULL OR for_workspace)
        AND NOT (country IS NOT NULL AND for_workspace)),
    CONSTRAINT commercial_adjustments_period CHECK (ends_at IS NULL OR ends_at >= starts_at),
    CONSTRAINT commercial_adjustments_approved CHECK (
        (status = 'pending') = (approved_at IS NULL)
        AND (approved_at IS NULL) = (approval_id IS NULL)),
    CONSTRAINT commercial_adjustments_ended CHECK (
        (status = 'ended') = (ended_at IS NOT NULL)
        AND (ended_at IS NULL) = (ended_by IS NULL))
);

CREATE INDEX commercial_adjustments_plan ON commercial_adjustments (plan_reference);
CREATE INDEX commercial_adjustments_country ON commercial_adjustments (country);

-- The workspace one discount is for.
CREATE TABLE workspace_commercial_adjustments (
    id            uuid        PRIMARY KEY,
    tenant_id     uuid        NOT NULL REFERENCES tenants (id) ON DELETE RESTRICT,
    adjustment_id uuid        NOT NULL UNIQUE
                              REFERENCES commercial_adjustments (id) ON DELETE RESTRICT,
    created_at    timestamptz NOT NULL
);

CREATE INDEX workspace_commercial_adjustments_tenant
    ON workspace_commercial_adjustments (tenant_id);

-- Terms never change. A pending discount is approved once; an approved one may end,
-- which brings its end forward and nothing else.
CREATE FUNCTION keep_commercial_adjustment_terms() RETURNS trigger
    LANGUAGE plpgsql SET search_path = pg_catalog, public
AS $$
BEGIN
    IF (NEW.reference, NEW.description, NEW.applies, NEW.basis_points, NEW.amount,
        NEW.currency, NEW.priority, NEW.stacks, NEW.plan_reference, NEW.country,
        NEW.for_workspace, NEW.starts_at, NEW.uses_limit, NEW.reason, NEW.created_by,
        NEW.created_at)
       IS DISTINCT FROM
       (OLD.reference, OLD.description, OLD.applies, OLD.basis_points, OLD.amount,
        OLD.currency, OLD.priority, OLD.stacks, OLD.plan_reference, OLD.country,
        OLD.for_workspace, OLD.starts_at, OLD.uses_limit, OLD.reason, OLD.created_by,
        OLD.created_at) THEN
        RAISE EXCEPTION 'the terms of a discount never change' USING ERRCODE = 'check_violation';
    END IF;
    IF NOT ((OLD.status = 'pending' AND NEW.status = 'approved'
             AND NEW.ends_at IS NOT DISTINCT FROM OLD.ends_at)
            OR (OLD.status = 'approved' AND NEW.status = 'ended'
                AND NEW.ends_at IS NOT NULL
                AND (OLD.ends_at IS NULL OR NEW.ends_at <= OLD.ends_at))) THEN
        RAISE EXCEPTION 'a discount is approved once, and may then only end'
            USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.approval_id IS DISTINCT FROM OLD.approval_id AND OLD.approval_id IS NOT NULL
       OR NEW.approved_at IS DISTINCT FROM OLD.approved_at AND OLD.approved_at IS NOT NULL THEN
        RAISE EXCEPTION 'an approval stays as it was' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER commercial_adjustments_keep_terms
    BEFORE UPDATE ON commercial_adjustments
    FOR EACH ROW EXECUTE FUNCTION keep_commercial_adjustment_terms();

ALTER TABLE commercial_adjustments           ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE workspace_commercial_adjustments ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

-- Staff only. A discount is added pending by whoever adds it; each change names
-- whoever made it.
CREATE POLICY staff_read ON commercial_adjustments FOR SELECT TO tickevents_app
    USING (acting_as_staff());
CREATE POLICY staff_add ON commercial_adjustments FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND created_by = current_user_id()
                AND updated_by = current_user_id() AND status = 'pending');
CREATE POLICY staff_change ON commercial_adjustments FOR UPDATE TO tickevents_app
    USING (acting_as_staff()) WITH CHECK (acting_as_staff() AND updated_by = current_user_id());

GRANT SELECT,
      INSERT (id, reference, description, applies, basis_points, amount, currency, priority,
              stacks, plan_reference, country, for_workspace, starts_at, ends_at, uses_limit,
              reason, created_by, created_at, updated_by, updated_at),
      UPDATE (status, ends_at, approval_id, approved_at, ended_by, ended_at, version,
              updated_by, updated_at)
   ON commercial_adjustments TO tickevents_app;

-- The workspace reads its own, and changes none.
CREATE POLICY tenant_isolation ON workspace_commercial_adjustments FOR SELECT TO tickevents_app
    USING (tenant_id = current_tenant_id());
GRANT SELECT ON workspace_commercial_adjustments TO tickevents_app;

-- The functions run as this login, which row-level security binds as well.
CREATE POLICY owner_read ON workspace_commercial_adjustments FOR SELECT TO CURRENT_USER
    USING (true);
CREATE POLICY owner_add ON workspace_commercial_adjustments FOR INSERT TO CURRENT_USER
    WITH CHECK (true);
CREATE POLICY owner_read ON commercial_adjustments FOR SELECT TO CURRENT_USER USING (true);

-- The workspace of each discount for one: one discount's, one workspace's, or all.
CREATE FUNCTION console_adjustment_workspaces(adjustment uuid, tenant uuid)
    RETURNS TABLE (adjustment_id uuid, tenant_id uuid, tenant_name text, tenant_status text)
    LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
    BEGIN ATOMIC
        SELECT w.adjustment_id, t.id, t.name, t.status
          FROM workspace_commercial_adjustments w
          JOIN tenants t ON t.id = w.tenant_id
         WHERE (adjustment IS NULL OR w.adjustment_id = adjustment)
           AND (tenant IS NULL OR w.tenant_id = tenant)
           AND acting_as_staff()
         ORDER BY t.name, t.id;
    END;

-- Names the workspace a pending discount is for, in the transaction that adds it.
-- Answers 'done', or why not: 'not_found' (the discount, which must be pending and for
-- one workspace, or the workspace), 'closed' (the workspace), 'exists' (it names one
-- already). NULL outside staff work.
CREATE FUNCTION console_link_workspace_adjustment(link uuid, adjustment uuid, tenant uuid,
                                                  at timestamptz)
    RETURNS text
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        workspace_status text;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        PERFORM 1 FROM commercial_adjustments a
         WHERE a.id = adjustment AND a.status = 'pending' AND a.for_workspace;
        IF NOT FOUND THEN
            RETURN 'not_found';
        END IF;
        SELECT t.status INTO workspace_status FROM tenants t WHERE t.id = tenant FOR UPDATE;
        IF NOT FOUND THEN
            RETURN 'not_found';
        END IF;
        IF workspace_status = 'closed' THEN
            RETURN 'closed';
        END IF;
        IF EXISTS (SELECT 1 FROM workspace_commercial_adjustments w
                    WHERE w.adjustment_id = adjustment) THEN
            RETURN 'exists';
        END IF;
        INSERT INTO workspace_commercial_adjustments (id, tenant_id, adjustment_id, created_at)
        VALUES (link, tenant, adjustment, at);
        RETURN 'done';
    END
    $$;

-- Writes into a workspace's history, without a name, that a discount for it was
-- approved or ended, in the terms the register holds. The platform's history is written
-- by the application under the staff member's name. Answers 'done', or 'not_found' when
-- the discount is for no single workspace. NULL outside staff work.
CREATE FUNCTION console_record_workspace_adjustment(adjustment uuid, action text,
                                                    at timestamptz, request uuid)
    RETURNS text
    LANGUAGE plpgsql VOLATILE SECURITY DEFINER SET search_path = pg_catalog, public
    AS $$
    DECLARE
        held record;
    BEGIN
        IF NOT acting_as_staff() THEN
            RETURN NULL;
        END IF;
        IF action IS NULL OR action NOT IN ('discount.approved', 'discount.ended') THEN
            RAISE EXCEPTION 'unknown change to a discount' USING ERRCODE = 'check_violation';
        END IF;
        SELECT a.reference, a.applies, a.basis_points, a.amount, a.currency, a.starts_at,
               a.ends_at, w.tenant_id
          INTO held
          FROM commercial_adjustments a
          JOIN workspace_commercial_adjustments w ON w.adjustment_id = a.id
         WHERE a.id = adjustment
           AND a.status = CASE action WHEN 'discount.approved' THEN 'approved' ELSE 'ended' END;
        IF NOT FOUND THEN
            RETURN 'not_found';
        END IF;
        INSERT INTO audit_events
            (id, tenant_id, actor_user_id, action, target_kind, target_id, changes, request_id,
             occurred_at)
        VALUES (new_id(), held.tenant_id, NULL, action, 'discount', adjustment,
                jsonb_strip_nulls(jsonb_build_object(
                    'reference', held.reference, 'applies', held.applies,
                    'basisPoints', held.basis_points, 'amount', held.amount,
                    'currency', held.currency, 'startsAt', held.starts_at,
                    'endsAt', held.ends_at)),
                request, at);
        RETURN 'done';
    END
    $$;

REVOKE ALL ON FUNCTION console_adjustment_workspaces(uuid, uuid),
                       console_link_workspace_adjustment(uuid, uuid, uuid, timestamptz),
                       console_record_workspace_adjustment(uuid, text, timestamptz, uuid)
    FROM PUBLIC;
GRANT EXECUTE ON FUNCTION console_adjustment_workspaces(uuid, uuid),
                          console_link_workspace_adjustment(uuid, uuid, uuid, timestamptz),
                          console_record_workspace_adjustment(uuid, text, timestamptz, uuid)
    TO tickevents_app;
