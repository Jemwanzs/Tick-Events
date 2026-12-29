-- Acceptance of legal documents (P04-M6 part 2, D-326).
--
-- Published versions become readable by everyone: they are the texts people are asked to
-- accept, and the public reads them before creating an account. Drafts stay with staff.
-- An acceptance records that one account accepted one published version, when and how.
-- It is evidence (P005 §32): nobody changes or removes it, not even its owner.

CREATE POLICY anyone_reads_published ON legal_document_versions FOR SELECT TO tickevents_app
    USING (state = 'published');
CREATE POLICY anyone_reads_published ON legal_documents FOR SELECT TO tickevents_app
    USING (EXISTS (SELECT 1 FROM legal_document_versions v
                    WHERE v.document_id = legal_documents.id AND v.state = 'published'));

CREATE TABLE legal_acceptances (
    id          uuid        PRIMARY KEY,
    user_id     uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    version_id  uuid        NOT NULL REFERENCES legal_document_versions (id) ON DELETE RESTRICT,
    -- Where it was accepted: on the form that creates the account, or when asked later
    -- because a new version came into force.
    way         text        NOT NULL CHECK (way IN ('registration', 'prompt')),
    accepted_at timestamptz NOT NULL,
    UNIQUE (user_id, version_id)
);

CREATE INDEX legal_acceptances_version ON legal_acceptances (version_id);

-- Only a published version that asks an account to accept it, and has started, can be
-- accepted. The service also checks that it is the version in force.
CREATE FUNCTION check_legal_acceptance() RETURNS trigger
    LANGUAGE plpgsql SET search_path = pg_catalog, public
AS $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM legal_document_versions v
         WHERE v.id = NEW.version_id AND v.state = 'published' AND v.acceptance = 'account'
           AND v.effective_from <= NEW.accepted_at)
    THEN
        RAISE EXCEPTION 'only a published version in force can be accepted'
            USING ERRCODE = 'check_violation';
    END IF;
    RETURN NEW;
END
$$;

CREATE TRIGGER legal_acceptances_check
    BEFORE INSERT ON legal_acceptances
    FOR EACH ROW EXECUTE FUNCTION check_legal_acceptance();

ALTER TABLE legal_acceptances ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

CREATE POLICY own_read ON legal_acceptances FOR SELECT TO tickevents_app
    USING (user_id = current_user_id());
CREATE POLICY own_add ON legal_acceptances FOR INSERT TO tickevents_app
    WITH CHECK (user_id = current_user_id());
CREATE POLICY staff_read ON legal_acceptances FOR SELECT TO tickevents_app
    USING (acting_as_staff());

GRANT SELECT, INSERT (id, user_id, version_id, way, accepted_at)
   ON legal_acceptances TO tickevents_app;
