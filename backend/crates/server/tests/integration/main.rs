//! One test program, so shared helpers are compiled once.

// Clippy exempts test functions from this rule, but not their helpers.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod accounts;
mod approvals;
mod audit;
mod common;
mod database;
mod devices;
mod discounts;
mod features;
mod governance;
mod http;
mod integrations;
mod jobs;
mod legal;
mod limits;
mod markets;
mod members;
mod passkeys;
mod people;
mod people_register;
mod plans;
mod quotes;
mod second_step;
mod staff;
mod staff_changes;
mod staff_invitations;
mod subscriptions;
mod support;
mod tenancy;
mod tenant_creation;
mod tenant_register;
mod tenant_states;
mod verification;
mod workspaces;
