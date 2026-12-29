-- Platform legal documents with versions (P04-M6 part 1, D-325).
--
-- The platform's own documents, with no tenant_id: terms, notices and agreements that
-- people and organizers read and, later, accept (part 2). A document is its lasting
-- reference and what it is for; its words are in versions. A draft is edited freely, is
-- reviewed by a named person, and is published only once a second person approves. From
-- then on it never changes: the database refuses it, so no code path can rewrite what
-- someone may have accepted (P005 §32: do not overwrite historical legal documents).

CREATE TABLE legal_documents (
    id          uuid        PRIMARY KEY,
    -- How staff and the public address it, such as terms-of-service. Never changes.
    reference   text        NOT NULL UNIQUE CHECK (reference ~ '^[a-z][a-z0-9-]{1,59}$'),
    -- The categories of P005 §32. The words are in code.
    kind        text        NOT NULL CHECK (kind IN (
                                'terms_of_service', 'privacy_notice', 'organizer_agreement',
                                'acceptable_use', 'cookie_policy', 'refund_policy',
                                'data_processing', 'country_terms')),
    -- Who it is written for.
    audience    text        NOT NULL CHECK (audience IN ('everyone', 'organizers', 'attendees')),
    -- Where it applies: none for everywhere, otherwise one country of the market register.
    -- Country terms always name one.
    country     text        REFERENCES markets (country) ON DELETE RESTRICT,
    created_by  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at  timestamptz NOT NULL,
    -- Who last changed any of its versions, and when.
    updated_by  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    updated_at  timestamptz NOT NULL,
    CONSTRAINT legal_documents_country_terms CHECK (kind <> 'country_terms' OR country IS NOT NULL),
    -- One document of a kind for one audience in one place, so which one applies is
    -- never in doubt.
    CONSTRAINT legal_documents_one_of_a_kind UNIQUE NULLS NOT DISTINCT (kind, audience, country)
);

CREATE TABLE legal_document_versions (
    id               uuid        PRIMARY KEY,
    document_id      uuid        NOT NULL REFERENCES legal_documents (id) ON DELETE RESTRICT,
    number           integer     NOT NULL CHECK (number > 0),
    state            text        NOT NULL DEFAULT 'draft' CHECK (state IN ('draft', 'published')),
    title            text        NOT NULL CHECK (char_length(title) BETWEEN 1 AND 120),
    -- The words, as plain text: a blank line starts a paragraph.
    body             text        NOT NULL CHECK (char_length(body) BETWEEN 1 AND 200000),
    -- What changed, for the reader as well as staff.
    change_summary   text        NOT NULL CHECK (char_length(change_summary) BETWEEN 1 AND 1000),
    -- When it is asked for (part 2): never, when an account is made, or when a workspace
    -- is set up (P05). The words are in code.
    acceptance       text        NOT NULL CHECK (acceptance IN ('none', 'account', 'workspace')),
    -- Raised by each change to a draft, so that two people editing cannot overwrite each
    -- other, and a review and an approval cover exactly what was read.
    revision         integer     NOT NULL DEFAULT 1 CHECK (revision > 0),
    -- Who reviewed this revision, as recorded by a member of staff: a statement such as
    -- the reviewer's name and capacity. Only a reviewed draft can be asked to publish.
    review_statement text        CHECK (char_length(review_statement) BETWEEN 1 AND 1000),
    reviewed_revision integer,
    reviewed_by      uuid        REFERENCES users (id) ON DELETE RESTRICT,
    reviewed_at      timestamptz,
    -- From when it applies: the moment it is published, or a later moment chosen when
    -- asked. Each published version starts after the one before it.
    effective_from   timestamptz,
    published_by     uuid        REFERENCES users (id) ON DELETE RESTRICT,
    published_at     timestamptz,
    created_by       uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at       timestamptz NOT NULL,
    updated_by       uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    updated_at       timestamptz NOT NULL,
    UNIQUE (document_id, number),
    CONSTRAINT legal_document_versions_reviewed CHECK (
        (review_statement IS NULL) = (reviewed_revision IS NULL)
        AND (review_statement IS NULL) = (reviewed_by IS NULL)
        AND (review_statement IS NULL) = (reviewed_at IS NULL)),
    CONSTRAINT legal_document_versions_published_once CHECK (
        (state = 'draft') = (published_at IS NULL)
        AND (published_at IS NULL) = (published_by IS NULL)
        AND (published_at IS NULL) = (effective_from IS NULL)),
    -- Nothing is published unreviewed, and what was reviewed is what was published.
    CONSTRAINT legal_document_versions_published_as_reviewed CHECK (
        state = 'draft' OR reviewed_revision = revision)
);

-- One draft per document at a time.
CREATE UNIQUE INDEX legal_document_versions_one_draft
    ON legal_document_versions (document_id) WHERE state = 'draft';

-- A published version keeps its words, its review and its start: nothing about it
-- changes again, and it never goes back to draft.
CREATE FUNCTION keep_published_legal_versions() RETURNS trigger
    LANGUAGE plpgsql SET search_path = pg_catalog, public
AS $$
BEGIN
    IF OLD.state = 'published' AND (
           NEW.document_id, NEW.number, NEW.state, NEW.title, NEW.body, NEW.change_summary,
           NEW.acceptance, NEW.revision, NEW.review_statement, NEW.reviewed_revision,
           NEW.reviewed_by, NEW.reviewed_at, NEW.effective_from, NEW.published_by,
           NEW.published_at)
       IS DISTINCT FROM (
           OLD.document_id, OLD.number, OLD.state, OLD.title, OLD.body, OLD.change_summary,
           OLD.acceptance, OLD.revision, OLD.review_statement, OLD.reviewed_revision,
           OLD.reviewed_by, OLD.reviewed_at, OLD.effective_from, OLD.published_by,
           OLD.published_at) THEN
        RAISE EXCEPTION 'a published legal document cannot change' USING ERRCODE = 'check_violation';
    END IF;
    IF NEW.document_id <> OLD.document_id OR NEW.number <> OLD.number THEN
        RAISE EXCEPTION 'a legal document version keeps its place' USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER legal_document_versions_keep_published
    BEFORE UPDATE ON legal_document_versions
    FOR EACH ROW EXECUTE FUNCTION keep_published_legal_versions();

ALTER TABLE legal_documents         ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE legal_document_versions ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY staff_read ON legal_documents FOR SELECT TO tickevents_app
    USING (acting_as_staff());
CREATE POLICY staff_add ON legal_documents FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND created_by = current_user_id()
                AND updated_by = current_user_id());
CREATE POLICY staff_change ON legal_documents FOR UPDATE TO tickevents_app
    USING (acting_as_staff()) WITH CHECK (acting_as_staff() AND updated_by = current_user_id());

CREATE POLICY staff_read ON legal_document_versions FOR SELECT TO tickevents_app
    USING (acting_as_staff());
CREATE POLICY staff_add ON legal_document_versions FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND state = 'draft' AND created_by = current_user_id()
                AND updated_by = current_user_id());
CREATE POLICY staff_change ON legal_document_versions FOR UPDATE TO tickevents_app
    USING (acting_as_staff()) WITH CHECK (acting_as_staff() AND updated_by = current_user_id());

GRANT SELECT, INSERT (id, reference, kind, audience, country, created_by, created_at,
                      updated_by, updated_at),
      UPDATE (updated_by, updated_at)
   ON legal_documents TO tickevents_app;
GRANT SELECT,
      INSERT (id, document_id, number, title, body, change_summary, acceptance, created_by,
              created_at, updated_by, updated_at),
      UPDATE (state, title, body, change_summary, acceptance, revision, review_statement,
              reviewed_revision, reviewed_by, reviewed_at, effective_from, published_by,
              published_at, updated_by, updated_at)
   ON legal_document_versions TO tickevents_app;
