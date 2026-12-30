-- Organizer types and verification requirements (P04-M6 part 3a, D-327, the console
-- part of D-164).
--
-- The platform's own configuration, with no tenant_id. An organizer type is what an
-- organizer says they are, within one of four groups. A requirement says what an
-- organizer provides, and what a reviewer checks, for a type, a country, a plan and
-- whether they sell tickets; every condition left empty means "any". Organizers choose a
-- type and are asked for what applies when onboarding arrives (P05-M2); reviewers judge
-- the cases (part 3b).
--
-- A requirement never changes once added: to change one, staff retire it and add
-- another. So a case can keep the exact requirements it was judged by (D-164). Platform
-- verification is not provider KYC or KYB, and is not regulatory approval (P005 §11).

CREATE TABLE organizer_types (
    id          uuid        PRIMARY KEY,
    -- How staff and records refer to it, such as sole_trader. Never changes.
    key         text        NOT NULL UNIQUE CHECK (key ~ '^[a-z][a-z0-9_]{1,59}$'),
    name        text        NOT NULL CHECK (char_length(name) BETWEEN 1 AND 80),
    description text        NOT NULL CHECK (char_length(description) BETWEEN 1 AND 500),
    -- The four groups onboarding offers first (D-164, IMG-31). The words are in code.
    "group"     text        NOT NULL CHECK ("group" IN ('individual', 'business', 'agency',
                                                        'organization')),
    -- A retired type is offered to nobody new; organizers who chose it keep it.
    status      text        NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'retired')),
    -- Raised by each change, so that two people editing cannot overwrite each other.
    version     integer     NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at  timestamptz NOT NULL,
    updated_by  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    updated_at  timestamptz NOT NULL
);

CREATE UNIQUE INDEX organizer_types_one_name ON organizer_types (lower(name));

CREATE TABLE verification_requirements (
    id                uuid        PRIMARY KEY,
    -- How staff and cases refer to it. Never reused, even once retired.
    key               text        NOT NULL UNIQUE CHECK (key ~ '^[a-z][a-z0-9_]{1,59}$'),
    -- What is asked for, such as "Certificate of incorporation".
    name              text        NOT NULL CHECK (char_length(name) BETWEEN 1 AND 120),
    -- What the organizer provides and what the reviewer checks.
    description       text        NOT NULL CHECK (char_length(description) BETWEEN 1 AND 1000),
    -- A document to upload, a detail to type, such as a registration number, or a
    -- statement to confirm. The words are in code.
    evidence          text        NOT NULL CHECK (evidence IN ('document', 'detail', 'statement')),
    -- The conditions. Empty means every type, every country, every plan.
    organizer_type_id uuid        REFERENCES organizer_types (id) ON DELETE RESTRICT,
    country           text        REFERENCES markets (country) ON DELETE RESTRICT,
    plan_reference    text        REFERENCES plans (reference) ON DELETE RESTRICT,
    -- Asked of every organizer it matches, or only of those who sell tickets, so that
    -- nobody running a small free event is asked for company papers (P006 §8).
    applies_to        text        NOT NULL CHECK (applies_to IN ('all_events', 'paid_events')),
    status            text        NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'retired')),
    created_by        uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at        timestamptz NOT NULL,
    retired_by        uuid        REFERENCES users (id) ON DELETE RESTRICT,
    retired_at        timestamptz,
    CONSTRAINT verification_requirements_retired CHECK (
        (status = 'retired') = (retired_at IS NOT NULL)
        AND (retired_at IS NULL) = (retired_by IS NULL))
);

ALTER TABLE organizer_types           ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE verification_requirements ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

-- Staff only for now. Onboarding (P05-M2) adds what organizers may read.
CREATE POLICY staff_read ON organizer_types FOR SELECT TO tickevents_app
    USING (acting_as_staff());
CREATE POLICY staff_add ON organizer_types FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND created_by = current_user_id()
                AND updated_by = current_user_id());
CREATE POLICY staff_change ON organizer_types FOR UPDATE TO tickevents_app
    USING (acting_as_staff()) WITH CHECK (acting_as_staff() AND updated_by = current_user_id());

CREATE POLICY staff_read ON verification_requirements FOR SELECT TO tickevents_app
    USING (acting_as_staff());
CREATE POLICY staff_add ON verification_requirements FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND status = 'active' AND created_by = current_user_id());
-- Retiring is the only change, and it is for good: a retired row is out of reach, and
-- the grant below covers nothing else.
CREATE POLICY staff_retire ON verification_requirements FOR UPDATE TO tickevents_app
    USING (acting_as_staff() AND status = 'active')
    WITH CHECK (acting_as_staff() AND status = 'retired' AND retired_by = current_user_id());

GRANT SELECT,
      INSERT (id, key, name, description, "group", created_by, created_at, updated_by,
              updated_at),
      UPDATE (name, description, "group", status, version, updated_by, updated_at)
   ON organizer_types TO tickevents_app;
GRANT SELECT,
      INSERT (id, key, name, description, evidence, organizer_type_id, country,
              plan_reference, applies_to, created_by, created_at),
      UPDATE (status, retired_by, retired_at)
   ON verification_requirements TO tickevents_app;
