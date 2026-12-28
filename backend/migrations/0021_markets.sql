-- Countries and markets, currencies and languages (P04-M4 part 1, D-294).
--
-- The platform's own configuration, with no tenant_id and nothing personal or secret.
-- Staff read and change it only inside a staff transaction. What is valid (ISO codes,
-- decimal places, the moves between states, which change opens a market) is in code,
-- where tests check it; these tables keep our choices and refuse what can never be
-- right. Nothing is added here: no market, currency or language exists until staff
-- add it, so no country is open by default.

-- A time zone a person or market may choose: an IANA name the database knows, as
-- browsers do, without the abbreviations that do not say where someone is. Used by
-- profiles and markets alike.
CREATE FUNCTION is_time_zone(name text) RETURNS boolean
    LANGUAGE sql STABLE SET search_path = pg_catalog, public
    RETURN name = 'UTC'
        OR (name ~ '^[A-Z][A-Za-z]+/' AND char_length(name) <= 64
            AND EXISTS (SELECT 1 FROM pg_timezone_names z WHERE z.name = is_time_zone.name));

CREATE TABLE currencies (
    id          uuid        PRIMARY KEY,
    -- ISO 4217. Its decimal places come from the table in code.
    code        text        NOT NULL UNIQUE CHECK (code ~ '^[A-Z]{3}$'),
    status      text        NOT NULL DEFAULT 'enabled' CHECK (status IN ('enabled', 'disabled')),
    -- Raised by each change, so that two people editing at once cannot overwrite each other.
    version     integer     NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at  timestamptz NOT NULL,
    updated_by  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    updated_at  timestamptz NOT NULL
);

CREATE TABLE languages (
    id           uuid        PRIMARY KEY,
    -- BCP 47, such as en, sw or pt-BR.
    tag          text        NOT NULL UNIQUE
                             CHECK (tag ~ '^[a-z]{2,3}(-[A-Z][a-z]{3})?(-([A-Z]{2}|[0-9]{3}))?$'),
    direction    text        NOT NULL CHECK (direction IN ('ltr', 'rtl')),
    -- Recorded by staff. The interface offers only the catalogues it ships.
    translation  text        NOT NULL CHECK (translation IN ('planned', 'translating', 'reviewed')),
    status       text        NOT NULL DEFAULT 'enabled' CHECK (status IN ('enabled', 'disabled')),
    version      integer     NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by   uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at   timestamptz NOT NULL,
    updated_by   uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    updated_at   timestamptz NOT NULL
);

CREATE TABLE markets (
    id                      uuid        PRIMARY KEY,
    -- ISO 3166-1 alpha-2. One market per country.
    country                 text        NOT NULL UNIQUE CHECK (country ~ '^[A-Z]{2}$'),
    status                  text        NOT NULL DEFAULT 'planned' CHECK (status IN (
                                            'planned', 'internal_testing', 'pilot', 'active',
                                            'restricted', 'suspended')),
    default_currency        text        NOT NULL,
    default_language        text        NOT NULL,
    -- An IANA name, checked against the database's own list when saved.
    default_timezone        text        NOT NULL CHECK (char_length(default_timezone) BETWEEN 1 AND 64),
    -- The telephone country code, such as +44.
    calling_code            text        NOT NULL CHECK (calling_code ~ '^\+[1-9][0-9]{0,3}$'),
    organizer_registration  boolean     NOT NULL DEFAULT false,
    event_publishing        boolean     NOT NULL DEFAULT false,
    paid_events             boolean     NOT NULL DEFAULT false,
    note                    text        CHECK (char_length(note) <= 1000),
    version                 integer     NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by              uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    created_at              timestamptz NOT NULL,
    updated_by              uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    updated_at              timestamptz NOT NULL,
    -- Paid events are published events.
    CONSTRAINT markets_paid_events_are_published CHECK (event_publishing OR NOT paid_events)
);

CREATE TABLE market_currencies (
    market_id  uuid NOT NULL REFERENCES markets (id) ON DELETE RESTRICT,
    currency   text NOT NULL REFERENCES currencies (code) ON DELETE RESTRICT,
    PRIMARY KEY (market_id, currency)
);

CREATE TABLE market_languages (
    market_id  uuid NOT NULL REFERENCES markets (id) ON DELETE RESTRICT,
    tag        text NOT NULL REFERENCES languages (tag) ON DELETE RESTRICT,
    PRIMARY KEY (market_id, tag)
);

CREATE TABLE market_timezones (
    market_id  uuid NOT NULL REFERENCES markets (id) ON DELETE RESTRICT,
    zone       text NOT NULL CHECK (char_length(zone) BETWEEN 1 AND 64),
    PRIMARY KEY (market_id, zone)
);

-- Each default is one of the market's own, checked when the transaction ends, so that
-- a market and its lists are written together.
ALTER TABLE markets
    ADD CONSTRAINT markets_default_currency_offered FOREIGN KEY (id, default_currency)
        REFERENCES market_currencies (market_id, currency) DEFERRABLE INITIALLY DEFERRED,
    ADD CONSTRAINT markets_default_language_offered FOREIGN KEY (id, default_language)
        REFERENCES market_languages (market_id, tag) DEFERRABLE INITIALLY DEFERRED,
    ADD CONSTRAINT markets_default_timezone_offered FOREIGN KEY (id, default_timezone)
        REFERENCES market_timezones (market_id, zone) DEFERRABLE INITIALLY DEFERRED;

-- The country launch checklist (GLOBALIZATION): which items are met, and a note. The
-- items are in code.
CREATE TABLE market_prerequisites (
    market_id   uuid        NOT NULL REFERENCES markets (id) ON DELETE RESTRICT,
    item        text        NOT NULL CHECK (item ~ '^[a-z_]{1,50}$'),
    met         boolean     NOT NULL,
    note        text        CHECK (char_length(note) <= 1000),
    updated_by  uuid        NOT NULL REFERENCES users (id) ON DELETE RESTRICT,
    updated_at  timestamptz NOT NULL,
    PRIMARY KEY (market_id, item)
);

ALTER TABLE currencies           ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE languages            ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE markets              ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE market_currencies    ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE market_languages     ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE market_timezones     ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;
ALTER TABLE market_prerequisites ENABLE ROW LEVEL SECURITY, FORCE ROW LEVEL SECURITY;

-- Staff only, for now. Onboarding (P05) and events (P06) will read open markets.
CREATE POLICY staff_read ON currencies FOR SELECT TO tickevents_app USING (acting_as_staff());
CREATE POLICY staff_add ON currencies FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND created_by = current_user_id() AND updated_by = current_user_id());
CREATE POLICY staff_change ON currencies FOR UPDATE TO tickevents_app
    USING (acting_as_staff()) WITH CHECK (acting_as_staff() AND updated_by = current_user_id());

CREATE POLICY staff_read ON languages FOR SELECT TO tickevents_app USING (acting_as_staff());
CREATE POLICY staff_add ON languages FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND created_by = current_user_id() AND updated_by = current_user_id());
CREATE POLICY staff_change ON languages FOR UPDATE TO tickevents_app
    USING (acting_as_staff()) WITH CHECK (acting_as_staff() AND updated_by = current_user_id());

CREATE POLICY staff_read ON markets FOR SELECT TO tickevents_app USING (acting_as_staff());
CREATE POLICY staff_add ON markets FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND created_by = current_user_id() AND updated_by = current_user_id()
                AND status = 'planned' AND NOT organizer_registration AND NOT event_publishing
                AND NOT paid_events);
CREATE POLICY staff_change ON markets FOR UPDATE TO tickevents_app
    USING (acting_as_staff()) WITH CHECK (acting_as_staff() AND updated_by = current_user_id());

CREATE POLICY staff_read ON market_currencies FOR SELECT TO tickevents_app USING (acting_as_staff());
CREATE POLICY staff_add ON market_currencies FOR INSERT TO tickevents_app WITH CHECK (acting_as_staff());
CREATE POLICY staff_remove ON market_currencies FOR DELETE TO tickevents_app USING (acting_as_staff());

CREATE POLICY staff_read ON market_languages FOR SELECT TO tickevents_app USING (acting_as_staff());
CREATE POLICY staff_add ON market_languages FOR INSERT TO tickevents_app WITH CHECK (acting_as_staff());
CREATE POLICY staff_remove ON market_languages FOR DELETE TO tickevents_app USING (acting_as_staff());

CREATE POLICY staff_read ON market_timezones FOR SELECT TO tickevents_app USING (acting_as_staff());
CREATE POLICY staff_add ON market_timezones FOR INSERT TO tickevents_app WITH CHECK (acting_as_staff());
CREATE POLICY staff_remove ON market_timezones FOR DELETE TO tickevents_app USING (acting_as_staff());

CREATE POLICY staff_read ON market_prerequisites FOR SELECT TO tickevents_app USING (acting_as_staff());
CREATE POLICY staff_add ON market_prerequisites FOR INSERT TO tickevents_app
    WITH CHECK (acting_as_staff() AND updated_by = current_user_id());
CREATE POLICY staff_change ON market_prerequisites FOR UPDATE TO tickevents_app
    USING (acting_as_staff()) WITH CHECK (acting_as_staff() AND updated_by = current_user_id());

GRANT SELECT, INSERT (id, code, created_by, created_at, updated_by, updated_at),
      UPDATE (status, version, updated_by, updated_at)
   ON currencies TO tickevents_app;
GRANT SELECT, INSERT (id, tag, direction, translation, created_by, created_at, updated_by, updated_at),
      UPDATE (direction, translation, status, version, updated_by, updated_at)
   ON languages TO tickevents_app;
GRANT SELECT,
      INSERT (id, country, default_currency, default_language, default_timezone, calling_code, note,
              created_by, created_at, updated_by, updated_at),
      UPDATE (status, default_currency, default_language, default_timezone, calling_code,
              organizer_registration, event_publishing, paid_events, note, version, updated_by,
              updated_at)
   ON markets TO tickevents_app;
GRANT SELECT, INSERT, DELETE ON market_currencies, market_languages, market_timezones TO tickevents_app;
GRANT SELECT, INSERT, UPDATE (met, note, updated_by, updated_at) ON market_prerequisites TO tickevents_app;
