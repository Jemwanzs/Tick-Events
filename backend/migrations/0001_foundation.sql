-- Proves the migration path. Business tables arrive with their own phases.

CREATE TABLE system_info (
    -- Allows exactly one row.
    singleton   boolean     PRIMARY KEY DEFAULT true CHECK (singleton),
    product     text        NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now()
);

INSERT INTO system_info (product) VALUES ('tickevents');

GRANT SELECT ON system_info TO tickevents_app;

-- The readiness check compares applied migrations with those in the binary.
GRANT SELECT ON _sqlx_migrations TO tickevents_app;
