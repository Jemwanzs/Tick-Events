-- Creates the logins and database for a new PostgreSQL server.
-- Run once with psql, connected to the "postgres" database as an administrator:
--   TICKEVENTS_MIGRATOR_PASSWORD=... TICKEVENTS_APP_PASSWORD=... psql ... -f bootstrap.sql
-- Migrations cannot do this, because they run as tickevents_migrator.

\set ON_ERROR_STOP on
\getenv migrator_password TICKEVENTS_MIGRATOR_PASSWORD
\getenv app_password TICKEVENTS_APP_PASSWORD

-- Owns the schema. Used only by the migrate command.
CREATE ROLE tickevents_migrator LOGIN PASSWORD :'migrator_password'
    NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS;

-- Used by the running application. Receives only explicit grants.
CREATE ROLE tickevents_app LOGIN PASSWORD :'app_password'
    NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS;

CREATE DATABASE tickevents OWNER tickevents_migrator;
REVOKE ALL ON DATABASE tickevents FROM PUBLIC;
GRANT CONNECT ON DATABASE tickevents TO tickevents_app;
