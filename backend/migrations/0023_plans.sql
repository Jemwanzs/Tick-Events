-- Plans with versions, prices and entitlements (P04-M5 part 1, D-304).
--
-- The platform's commercial terms, with no tenant_id: subscriptions, which belong to a
-- workspace, arrive in part 2. A plan is only its reference; everything a customer
-- would see or pay is in a version. A version is edited while it is a draft, published
-- once a second person approves, and from then on never changes: the database refuses
-- it, so no code path can rewrite terms someone may have agreed to (P005 §14). Nothing
-- here charges anyone: no billing exists until P12 (D-151).

CREATE TABLE plans (
    id          uuid        PRIMARY KEY,
    -- How staff and later invoices refer to it, such as growth. Never changes.
    reference   text        NOT NULL UNIQUE CHECK (reference ~ '^[a-z][a-z0-9-]{1,39}$'),
    created_by  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at  timestamptz NOT NULL,
    -- Who last changed any of its versions, and when.
    updated_by  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    updated_at  timestamptz NOT NULL
);

CREATE TABLE plan_versions (
    id              uuid        PRIMARY KEY,
    plan_id         uuid        NOT NULL REFERENCES plans (id) ON DELETE RESTRICT,
    number          integer     NOT NULL CHECK (number > 0),
    state           text        NOT NULL DEFAULT 'draft'
                                CHECK (state IN ('draft', 'published', 'retired', 'archived')),
    name            text        NOT NULL CHECK (char_length(name) BETWEEN 1 AND 80),
    description     text        CHECK (char_length(description) <= 1000),
    -- How it is paid for. The words are in code.
    billing         text        NOT NULL CHECK (billing IN (
                                    'free', 'monthly', 'quarterly', 'annual', 'per_event',
                                    'contract')),
    trial_days      integer     NOT NULL DEFAULT 0 CHECK (trial_days BETWEEN 0 AND 365),
    grace_days      integer     NOT NULL DEFAULT 0 CHECK (grace_days BETWEEN 0 AND 90),
    -- ISO 3166-1 alpha-2 codes where it may be offered, checked in code. Offering it
    -- there still needs an open market (D-294).
    markets         text[]      NOT NULL DEFAULT '{}' CHECK (cardinality(markets) <= 250),
    note            text        CHECK (char_length(note) <= 1000),
    -- Raised by each change to a draft, so that two people editing cannot overwrite
    -- each other and an approval covers exactly what was asked.
    revision        integer     NOT NULL DEFAULT 1 CHECK (revision > 0),
    -- From when its terms apply: the moment it is published (D-304).
    effective_from  timestamptz,
    published_by    uuid        REFERENCES users (id) ON DELETE RESTRICT,
    published_at    timestamptz,
    retired_by      uuid        REFERENCES users (id) ON DELETE RESTRICT,
    retired_at      timestamptz,
    archived_by     uuid        REFERENCES users (id) ON DELETE RESTRICT,
    archived_at     timestamptz,
    created_by      uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at      timestamptz NOT NULL,
    updated_by      uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    updated_at      timestamptz NOT NULL,
    UNIQUE (plan_id, number),
    CONSTRAINT plan_versions_published_once CHECK (
        (state = 'draft') = (published_at IS NULL)
        AND (published_at IS NULL) = (published_by IS NULL)
        AND (published_at IS NULL) = (effective_from IS NULL)),
    CONSTRAINT plan_versions_retired CHECK (
        (state IN ('retired', 'archived')) = (retired_at IS NOT NULL)
        AND (retired_at IS NULL) = (retired_by IS NULL)),
    CONSTRAINT plan_versions_archived CHECK (
        (state = 'archived') = (archived_at IS NOT NULL)
        AND (archived_at IS NULL) = (archived_by IS NULL))
);

-- One draft and one published version per plan at a time.
CREATE UNIQUE INDEX plan_versions_one_draft ON plan_versions (plan_id) WHERE state = 'draft';
CREATE UNIQUE INDEX plan_versions_one_published
    ON plan_versions (plan_id) WHERE state = 'published';

-- A price in one currency. Amounts are whole minor units; the fee is in basis points,
-- 2.5% being 250 (D-149). Processing fees, taxes and refunds are not here (P005 §15).
CREATE TABLE plan_prices (
    plan_version_id    uuid    NOT NULL REFERENCES plan_versions (id) ON DELETE RESTRICT,
    -- ISO 4217, checked in code against the currency register.
    currency           text    NOT NULL CHECK (currency ~ '^[A-Z]{3}$'),
    -- For each period of its billing, or for each event; nothing when free.
    base_amount        bigint  NOT NULL CHECK (base_amount BETWEEN 0 AND 9007199254740991),
    fee_basis_points   integer NOT NULL CHECK (fee_basis_points BETWEEN 0 AND 10000),
    ticket_fee_amount  bigint  NOT NULL
                               CHECK (ticket_fee_amount BETWEEN 0 AND 9007199254740991),
    PRIMARY KEY (plan_version_id, currency)
);

-- What a version includes. A key that is missing is not included. The keys, and
-- whether each is a limit or a switch, are in code.
CREATE TABLE plan_entitlements (
    plan_version_id  uuid    NOT NULL REFERENCES plan_versions (id) ON DELETE RESTRICT,
    key              text    NOT NULL CHECK (key ~ '^[a-z][a-z_]{1,59}$'),
    included         boolean NOT NULL,
    -- A limit's largest number; none means no limit. Always none for a switch.
    quantity         integer CHECK (quantity >= 0),
    PRIMARY KEY (plan_version_id, key),
    CONSTRAINT plan_entitlements_quantity_when_included CHECK (included OR quantity IS NULL)
);

-- A version that has left draft keeps its terms: only its state may move on, forward,
-- and with it who moved it and when.
CREATE FUNCTION keep_published_plan_terms() RETURNS trigger
    LANGUAGE plpgsql SET search_path = pg_catalog, public
AS $$
BEGIN
    IF OLD.state <> 'draft' AND (
           NEW.plan_id, NEW.number, NEW.name, NEW.description, NEW.billing, NEW.trial_days,
           NEW.grace_days, NEW.markets, NEW.note, NEW.revision, NEW.effective_from,
           NEW.published_by, NEW.published_at)
       IS DISTINCT FROM (
           OLD.plan_id, OLD.number, OLD.name, OLD.description, OLD.billing, OLD.trial_days,
           OLD.grace_days, OLD.markets, OLD.note, OLD.revision, OLD.effective_from,
           OLD.published_by, OLD.published_at) THEN
        RAISE EXCEPTION 'a published plan version cannot change' USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.state <> OLD.state AND (OLD.state, NEW.state) NOT IN (
           ('draft', 'published'), ('published', 'retired'), ('retired', 'archived')) THEN
        RAISE EXCEPTION 'a plan version cannot go from % to %', OLD.state, NEW.state
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER plan_versions_keep_terms
    BEFORE UPDATE ON plan_versions
    FOR EACH ROW EXECUTE FUNCTION keep_published_plan_terms();

-- Prices and entitlements change only with a draft.
CREATE FUNCTION only_draft_plan_terms() RETURNS trigger
    LANGUAGE plpgsql SET search_path = pg_catalog, public
AS $$
DECLARE
    version_id uuid;
BEGIN
    IF TG_OP = 'DELETE' THEN
        version_id := OLD.plan_version_id;
    ELSE
        version_id := NEW.plan_version_id;
    END IF;
    IF TG_OP = 'UPDATE' AND OLD.plan_version_id <> NEW.plan_version_id
       OR NOT EXISTS (SELECT 1 FROM plan_versions WHERE id = version_id AND state = 'draft') THEN
        RAISE EXCEPTION 'only a draft plan version can change' USING ERRCODE = 'check_violation';
    END IF;
    IF TG_OP = 'DELETE' THEN
        RETURN OLD;
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER plan_prices_only_draft
    BEFORE INSERT OR UPDATE OR DELETE ON plan_prices
    FOR EACH ROW EXECUTE FUNCTION only_draft_plan_terms();
CREATE TRIGGER plan_entitlements_only_draft
    BEFORE INSERT OR UPDATE OR DELETE ON plan_entitlements
    FOR EACH ROW EXECUTE FUNCTION only_draft_plan_terms();

ALTER TABLE plans             ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE plan_versions     ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE plan_prices       ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE plan_entitlements ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY staff_read ON plans FOR SELECT TO tickevents_app USING (acting_as_staff());
CREATE POLICY staff_add ON plans FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND created_by = current_user_id()
                AND updated_by = current_user_id());
CREATE POLICY staff_change ON plans FOR UPDATE TO tickevents_app
    USING (acting_as_staff()) WITH CHECK (acting_as_staff() AND updated_by = current_user_id());

CREATE POLICY staff_read ON plan_versions FOR SELECT TO tickevents_app USING (acting_as_staff());
CREATE POLICY staff_add ON plan_versions FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND state = 'draft' AND created_by = current_user_id()
                AND updated_by = current_user_id());
CREATE POLICY staff_change ON plan_versions FOR UPDATE TO tickevents_app
    USING (acting_as_staff()) WITH CHECK (acting_as_staff() AND updated_by = current_user_id());

CREATE POLICY staff_read ON plan_prices FOR SELECT TO tickevents_app USING (acting_as_staff());
CREATE POLICY staff_add ON plan_prices FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff());
CREATE POLICY staff_remove ON plan_prices FOR DELETE TO tickevents_app
    USING (acting_as_staff());

CREATE POLICY staff_read ON plan_entitlements FOR SELECT TO tickevents_app
    USING (acting_as_staff());
CREATE POLICY staff_add ON plan_entitlements FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff());
CREATE POLICY staff_remove ON plan_entitlements FOR DELETE TO tickevents_app
    USING (acting_as_staff());

GRANT SELECT, INSERT (id, reference, created_by, created_at, updated_by, updated_at),
      UPDATE (updated_by, updated_at)
   ON plans TO tickevents_app;
GRANT SELECT,
      INSERT (id, plan_id, number, name, description, billing, trial_days, grace_days, markets,
              note, created_by, created_at, updated_by, updated_at),
      UPDATE (state, name, description, billing, trial_days, grace_days, markets, note,
              revision, effective_from, published_by, published_at, retired_by, retired_at,
              archived_by, archived_at, updated_by, updated_at)
   ON plan_versions TO tickevents_app;
-- A draft's prices and entitlements are replaced as a whole when it is saved.
GRANT SELECT, INSERT, DELETE ON plan_prices TO tickevents_app;
GRANT SELECT, INSERT, DELETE ON plan_entitlements TO tickevents_app;
