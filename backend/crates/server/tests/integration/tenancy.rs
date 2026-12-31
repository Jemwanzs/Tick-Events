//! Tenant isolation, TEN-1 to TEN-6, against real PostgreSQL with the
//! application login. TEN-7 is in `database.rs`.

use secrecy::SecretString;
use sqlx::{PgConnection, PgPool};
use tickevents_core::id::{TenantId, UserId};
use tickevents_server::db;
use tickevents_tenancy::{AccessError, TenantTx, UserTx};
use uuid::Uuid;

use crate::common::TestDatabase;

/// Tables that hold no tenant data, with the reason. Everything else in the
/// schema must be tenant-owned. Changing this list needs a security review.
const NOT_TENANT_OWNED: [(&str, &str); 50] = [
    ("_sqlx_migrations", "migration history"),
    (
        "account_events",
        "a person's own account; policies use the person",
    ),
    (
        "approval_actions",
        "steps of the platform's own requests; only staff read them",
    ),
    (
        "approval_requests",
        "the platform's own requests; only staff read them",
    ),
    (
        "commercial_adjustments",
        "the platform's discounts for plans and countries; only staff read them",
    ),
    (
        "currencies",
        "the platform's register of currencies; only staff read it",
    ),
    ("devices", "browsers a person signed in with"),
    ("email_changes", "a person's own change of address"),
    ("email_tokens", "links sent to a person"),
    (
        "feature_flag_rules",
        "rules of a flag for a plan or a country; every transaction reads them, staff change them",
    ),
    (
        "feature_flags",
        "the platform's feature flags; every transaction reads them, staff change them",
    ),
    (
        "languages",
        "the platform's register of languages; only staff read it",
    ),
    (
        "legal_acceptances",
        "a person's own acceptance of a published legal version; staff read them",
    ),
    (
        "legal_document_versions",
        "the words of the platform's legal documents; anyone reads published ones, staff the rest",
    ),
    (
        "legal_documents",
        "the platform's legal documents; anyone reads published ones, staff the rest",
    ),
    (
        "integration_credentials",
        "the platform's own integration credentials, sealed; only staff reach them",
    ),
    (
        "integrations",
        "the platform's integration registry; only staff read it",
    ),
    (
        "market_currencies",
        "currencies a market offers; only staff read them",
    ),
    (
        "market_languages",
        "languages a market offers; only staff read them",
    ),
    (
        "market_prerequisites",
        "a market's launch checklist; only staff read it",
    ),
    (
        "market_timezones",
        "time zones a market offers; only staff read them",
    ),
    (
        "markets",
        "the platform's countries and markets; only staff read them",
    ),
    (
        "jobs",
        "some belong to a person alone; only the queue reads them",
    ),
    (
        "platform_events",
        "what was done to the platform; only staff read it",
    ),
    (
        "organizer_types",
        "the platform's organizer types; only staff read them",
    ),
    (
        "passkey_challenges",
        "passkey ceremonies under way, each seen only through its own hash; policies use the person",
    ),
    ("passkeys", "a person's own passkeys, public halves only"),
    (
        "plan_entitlements",
        "what the platform's plans include; only staff read them",
    ),
    (
        "plan_prices",
        "the prices of the platform's plans; only staff read them",
    ),
    (
        "plan_versions",
        "the terms of the platform's plans; only staff read them",
    ),
    ("plans", "the platform's plans; only staff read them"),
    (
        "platform_settings",
        "rules for the whole platform; nothing personal or secret",
    ),
    ("rate_limits", "counts for keyed hashes"),
    ("recovery_codes", "a person's own codes, as hashes"),
    ("sessions", "a session identifies a person, never a tenant"),
    (
        "staff_invitation_links",
        "hashes of the links of staff invitations",
    ),
    (
        "staff_invitation_roles",
        "roles a staff invitation offers; staff and the link holder read them",
    ),
    (
        "staff_invitations",
        "invitations to the platform's staff; staff and the link holder read them",
    ),
    ("staff_roles", "a staff member's own roles"),
    (
        "staff_suspensions",
        "whether a staff member is suspended; staff read them",
    ),
    (
        "support_case_events",
        "the status history of a person's own support cases; the person adds, staff read",
    ),
    (
        "support_case_messages",
        "messages in a person's own support cases; policies use the person",
    ),
    (
        "support_case_notes",
        "staff notes on support cases; the application cannot read them",
    ),
    (
        "support_cases",
        "a person's own support cases (D-329); the workspace named grants nothing",
    ),
    ("system_info", "product identifier"),
    ("tenants", "is the tenant; policies use its id"),
    ("user_factors", "a person's own authenticator app"),
    ("user_passwords", "a person's own password hash"),
    (
        "users",
        "a person may join several tenants; policies use the person",
    ),
    (
        "verification_requirements",
        "what the platform asks organizers to provide; only staff read them",
    ),
];

/// Of those, the ones that hold nothing about any person or workspace.
const WITHOUT_POLICIES: [&str; 3] = ["_sqlx_migrations", "rate_limits", "system_info"];

/// Those whose policies check the person instead of the tenant.
const PERSON_OWNED: [&str; 17] = [
    "account_events",
    "devices",
    "email_changes",
    "email_tokens",
    "legal_acceptances",
    "passkey_challenges",
    "passkeys",
    "recovery_codes",
    "sessions",
    "staff_roles",
    "staff_suspensions",
    "support_case_events",
    "support_case_messages",
    "support_cases",
    "user_factors",
    "user_passwords",
    "users",
];

pub const ANA: UserId = UserId(Uuid::from_u128(0xa));
pub const BEN: UserId = UserId(Uuid::from_u128(0xb));
/// Belongs to both workspaces.
const CAT: UserId = UserId(Uuid::from_u128(0xc));
pub const NORTH: TenantId = TenantId(Uuid::from_u128(0x1));
pub const SOUTH: TenantId = TenantId(Uuid::from_u128(0x2));

const SEED: &str = "
    INSERT INTO users (id, first_name, email) VALUES
      ('00000000-0000-0000-0000-00000000000a', 'Ana', 'ana@example.test'),
      ('00000000-0000-0000-0000-00000000000b', 'Ben', 'ben@example.test'),
      ('00000000-0000-0000-0000-00000000000c', 'Cat', 'cat@example.test');
    INSERT INTO tenants (id, name, status) VALUES
      ('00000000-0000-0000-0000-000000000001', 'North', 'active'),
      ('00000000-0000-0000-0000-000000000002', 'South', 'active');
    INSERT INTO memberships (id, tenant_id, user_id) VALUES
      ('00000000-0000-0000-0001-00000000000a', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-00000000000a'),
      ('00000000-0000-0000-0001-00000000000c', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0000-00000000000c'),
      ('00000000-0000-0000-0002-00000000000b', '00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-00000000000b'),
      ('00000000-0000-0000-0002-00000000000c', '00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0000-00000000000c');
    INSERT INTO membership_roles (id, tenant_id, membership_id, role) VALUES
      ('00000000-0000-0000-0011-00000000000a', '00000000-0000-0000-0000-000000000001', '00000000-0000-0000-0001-00000000000a', 'owner'),
      ('00000000-0000-0000-0012-00000000000b', '00000000-0000-0000-0000-000000000002', '00000000-0000-0000-0002-00000000000b', 'owner');
";

pub async fn seeded() -> TestDatabase {
    let database = TestDatabase::migrated().await;
    database.as_admin(SEED).await;
    database
}

pub async fn count(connection: &mut PgConnection, table: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT count(*) FROM {table}")))
        .fetch_one(connection)
        .await
        .unwrap()
}

/// The tenants whose rows are visible in a table.
async fn visible(connection: &mut PgConnection, table: &str) -> Vec<Uuid> {
    let column = if table == "tenants" {
        "id"
    } else {
        "tenant_id"
    };
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT DISTINCT {column} FROM {table} ORDER BY 1"
    )))
    .fetch_all(connection)
    .await
    .unwrap()
}

pub fn code(error: &sqlx::Error) -> String {
    error
        .as_database_error()
        .and_then(|e| e.code())
        .unwrap_or_default()
        .into_owned()
}

/// Every way the schema breaks the isolation rules.
async fn isolation_faults(pool: &PgPool) -> Vec<String> {
    let names: Vec<&str> = NOT_TENANT_OWNED.iter().map(|(name, _)| *name).collect();
    sqlx::query_scalar(
        "WITH tables AS (
             SELECT c.oid, c.relname, c.relrowsecurity, c.relforcerowsecurity
               FROM pg_class c
              WHERE c.relnamespace = 'public'::regnamespace AND c.relkind IN ('r', 'p')
         ),
         owned AS (SELECT * FROM tables WHERE relname <> ALL ($1)),
         tenant_column AS (
             SELECT attrelid, attnum FROM pg_attribute
              WHERE attname = 'tenant_id' AND attnotnull AND NOT attisdropped
                AND atttypid = 'uuid'::regtype
         )
         SELECT relname || ': no required tenant_id' FROM owned
          WHERE oid NOT IN (SELECT attrelid FROM tenant_column)
         UNION ALL
         SELECT relname || ': row-level security is not enabled and forced' FROM tables
          WHERE relname <> ALL ($2) AND NOT (relrowsecurity AND relforcerowsecurity)
         UNION ALL
         SELECT relname || ': no policy' FROM tables
          WHERE relname <> ALL ($2) AND oid NOT IN (SELECT polrelid FROM pg_policy)
         UNION ALL
         SELECT tablename || ': policy ' || policyname || ' does not check the tenant' FROM pg_policies
          WHERE schemaname = 'public' AND tablename <> ALL ($3)
            -- What binds the owner of the schema is not a way in for the application.
            AND roles <> '{tickevents_migrator}'
            -- The platform's own records, in a transaction of someone who has a role, word
            -- for word. Each one starts with that check, so nothing else can widen it.
            AND (tablename, cmd, coalesce(qual, ''), coalesce(with_check, '')) NOT IN (
                ('platform_events', 'SELECT', 'acting_as_staff()', ''),
                ('platform_events', 'INSERT', '',
                 '(acting_as_staff() AND (actor_user_id = current_user_id()))'),
                ('platform_settings', 'SELECT', 'true', ''),
                ('platform_settings', 'UPDATE', 'acting_as_staff()',
                 '(acting_as_staff() AND (updated_by = current_user_id()))'),
                ('approval_requests', 'SELECT', 'acting_as_staff()', ''),
                ('approval_requests', 'INSERT', '',
                 '(acting_as_staff() AND (requested_by = current_user_id()) AND (status = ''pending''::text) AND (decided_by IS NULL))'),
                ('approval_requests', 'UPDATE', 'acting_as_staff()', 'acting_as_staff()'),
                ('approval_actions', 'SELECT', 'acting_as_staff()', ''),
                ('approval_actions', 'INSERT', '',
                 '(acting_as_staff() AND ((actor_user_id = current_user_id()) OR ((actor_user_id IS NULL) AND (action = ''expired''::text))))'),
                ('staff_invitations', 'SELECT', 'acting_as_staff()', ''),
                ('staff_invitations', 'INSERT', '',
                 '(acting_as_staff() AND (invited_by = current_user_id()) AND (status = ANY (ARRAY[''awaiting_approval''::text, ''pending''::text])) AND (accepted_by IS NULL))'),
                ('staff_invitations', 'UPDATE', 'acting_as_staff()',
                 '(acting_as_staff() AND (status = ANY (ARRAY[''pending''::text, ''withdrawn''::text])) AND (accepted_by IS NULL))'),
                ('staff_invitation_roles', 'SELECT', 'acting_as_staff()', ''),
                ('staff_invitation_links', 'SELECT', 'acting_as_staff()', ''),
                ('staff_invitation_links', 'INSERT', '', 'acting_as_staff()'),
                ('staff_invitation_links', 'DELETE', 'acting_as_staff()', ''),
                -- Countries and markets, currencies and languages (D-294): staff only,
                -- and each row names whoever wrote it. A market starts closed.
                ('currencies', 'SELECT', 'acting_as_staff()', ''),
                ('currencies', 'INSERT', '',
                 '(acting_as_staff() AND (created_by = current_user_id()) AND (updated_by = current_user_id()))'),
                ('currencies', 'UPDATE', 'acting_as_staff()',
                 '(acting_as_staff() AND (updated_by = current_user_id()))'),
                ('languages', 'SELECT', 'acting_as_staff()', ''),
                ('languages', 'INSERT', '',
                 '(acting_as_staff() AND (created_by = current_user_id()) AND (updated_by = current_user_id()))'),
                ('languages', 'UPDATE', 'acting_as_staff()',
                 '(acting_as_staff() AND (updated_by = current_user_id()))'),
                ('markets', 'SELECT', 'acting_as_staff()', ''),
                ('markets', 'INSERT', '',
                 '(acting_as_staff() AND (created_by = current_user_id()) AND (updated_by = current_user_id()) AND (status = ''planned''::text) AND (NOT organizer_registration) AND (NOT event_publishing) AND (NOT paid_events))'),
                ('markets', 'UPDATE', 'acting_as_staff()',
                 '(acting_as_staff() AND (updated_by = current_user_id()))'),
                ('market_currencies', 'SELECT', 'acting_as_staff()', ''),
                ('market_currencies', 'INSERT', '', 'acting_as_staff()'),
                ('market_currencies', 'DELETE', 'acting_as_staff()', ''),
                ('market_languages', 'SELECT', 'acting_as_staff()', ''),
                ('market_languages', 'INSERT', '', 'acting_as_staff()'),
                ('market_languages', 'DELETE', 'acting_as_staff()', ''),
                ('market_timezones', 'SELECT', 'acting_as_staff()', ''),
                ('market_timezones', 'INSERT', '', 'acting_as_staff()'),
                ('market_timezones', 'DELETE', 'acting_as_staff()', ''),
                ('market_prerequisites', 'SELECT', 'acting_as_staff()', ''),
                ('market_prerequisites', 'INSERT', '',
                 '(acting_as_staff() AND (updated_by = current_user_id()))'),
                ('market_prerequisites', 'UPDATE', 'acting_as_staff()',
                 '(acting_as_staff() AND (updated_by = current_user_id()))'),
                -- The integration registry (D-296): staff only. Credentials are added
                -- waiting, by whoever adds them; the columns that hold a value are not
                -- granted to read at all.
                ('integrations', 'SELECT', 'acting_as_staff()', ''),
                ('integrations', 'INSERT', '',
                 '(acting_as_staff() AND (created_by = current_user_id()) AND (updated_by = current_user_id()))'),
                ('integrations', 'UPDATE', 'acting_as_staff()',
                 '(acting_as_staff() AND (updated_by = current_user_id()))'),
                ('integration_credentials', 'SELECT', 'acting_as_staff()', ''),
                ('integration_credentials', 'INSERT', '',
                 '(acting_as_staff() AND (created_by = current_user_id()) AND (state = ''pending''::text))'),
                ('integration_credentials', 'UPDATE', 'acting_as_staff()', 'acting_as_staff()'),
                -- Plans (D-304): staff only; drafts are added by whoever adds them,
                -- and published terms are kept by triggers, not by policies.
                ('plans', 'SELECT', 'acting_as_staff()', ''),
                ('plans', 'INSERT', '',
                 '(acting_as_staff() AND (created_by = current_user_id()) AND (updated_by = current_user_id()))'),
                ('plans', 'UPDATE', 'acting_as_staff()',
                 '(acting_as_staff() AND (updated_by = current_user_id()))'),
                ('plan_versions', 'SELECT', 'acting_as_staff()', ''),
                ('plan_versions', 'INSERT', '',
                 '(acting_as_staff() AND (state = ''draft''::text) AND (created_by = current_user_id()) AND (updated_by = current_user_id()))'),
                ('plan_versions', 'UPDATE', 'acting_as_staff()',
                 '(acting_as_staff() AND (updated_by = current_user_id()))'),
                ('plan_prices', 'SELECT', 'acting_as_staff()', ''),
                ('plan_prices', 'INSERT', '', 'acting_as_staff()'),
                ('plan_prices', 'DELETE', 'acting_as_staff()', ''),
                ('plan_entitlements', 'SELECT', 'acting_as_staff()', ''),
                ('plan_entitlements', 'INSERT', '', 'acting_as_staff()'),
                ('plan_entitlements', 'DELETE', 'acting_as_staff()', ''),
                -- Feature flags (D-321): every transaction reads a flag and its rules for
                -- plans and countries, as with platform settings, so that a module can
                -- ask inside a workspace; staff change them, and each row names whoever
                -- wrote it. A new flag starts active and off for everyone. Rules for one
                -- workspace carry tenant_id and are not among these.
                ('feature_flags', 'SELECT', 'true', ''),
                ('feature_flags', 'INSERT', '',
                 '(acting_as_staff() AND (created_by = current_user_id()) AND (updated_by = current_user_id()) AND (status = ''active''::text) AND (NOT enabled))'),
                ('feature_flags', 'UPDATE', 'acting_as_staff()',
                 '(acting_as_staff() AND (updated_by = current_user_id()))'),
                ('feature_flag_rules', 'SELECT', 'true', ''),
                ('feature_flag_rules', 'INSERT', '',
                 '(acting_as_staff() AND (created_by = current_user_id()))'),
                ('feature_flag_rules', 'DELETE', 'acting_as_staff()', ''),
                -- Discounts (D-324): staff only. One is added pending by whoever adds it,
                -- and its terms are kept by a trigger, not by policies. Discounts for one
                -- workspace name it in a table that carries tenant_id.
                ('commercial_adjustments', 'SELECT', 'acting_as_staff()', ''),
                ('commercial_adjustments', 'INSERT', '',
                 '(acting_as_staff() AND (created_by = current_user_id()) AND (updated_by = current_user_id()) AND (status = ''pending''::text))'),
                ('commercial_adjustments', 'UPDATE', 'acting_as_staff()',
                 '(acting_as_staff() AND (updated_by = current_user_id()))'),
                -- Legal documents (D-325): staff only; drafts are added by whoever adds
                -- them, and published versions are kept by a trigger, not by policies.
                ('legal_documents', 'SELECT', 'acting_as_staff()', ''),
                ('legal_documents', 'INSERT', '',
                 '(acting_as_staff() AND (created_by = current_user_id()) AND (updated_by = current_user_id()))'),
                ('legal_documents', 'UPDATE', 'acting_as_staff()',
                 '(acting_as_staff() AND (updated_by = current_user_id()))'),
                ('legal_document_versions', 'SELECT', 'acting_as_staff()', ''),
                ('legal_document_versions', 'INSERT', '',
                 '(acting_as_staff() AND (state = ''draft''::text) AND (created_by = current_user_id()) AND (updated_by = current_user_id()))'),
                ('legal_document_versions', 'UPDATE', 'acting_as_staff()',
                 '(acting_as_staff() AND (updated_by = current_user_id()))'),
                -- Organizer types and requirements (D-327): staff only; each row names
                -- whoever wrote it. A requirement is added active and its only change is
                -- retiring it, for good: a retired row is out of reach of any update.
                ('organizer_types', 'SELECT', 'acting_as_staff()', ''),
                ('organizer_types', 'INSERT', '',
                 '(acting_as_staff() AND (created_by = current_user_id()) AND (updated_by = current_user_id()))'),
                ('organizer_types', 'UPDATE', 'acting_as_staff()',
                 '(acting_as_staff() AND (updated_by = current_user_id()))'),
                ('verification_requirements', 'SELECT', 'acting_as_staff()', ''),
                ('verification_requirements', 'INSERT', '',
                 '(acting_as_staff() AND (status = ''active''::text) AND (created_by = current_user_id()))'),
                ('verification_requirements', 'UPDATE', '(acting_as_staff() AND (status = ''active''::text))',
                 '(acting_as_staff() AND (status = ''retired''::text) AND (retired_by = current_user_id()))'),
                -- Published versions are public (D-326): the texts people accept, read
                -- before an account exists. Drafts stay with staff.
                ('legal_document_versions', 'SELECT', '(state = ''published''::text)', ''))
            AND NOT (tablename = 'legal_documents' AND policyname = 'anyone_reads_published'
                     AND cmd = 'SELECT' AND with_check IS NULL
                     AND regexp_replace(qual, '[[:space:]]+', ' ', 'g') =
                         '(EXISTS ( SELECT 1 FROM legal_document_versions v WHERE ((v.document_id = legal_documents.id) AND (v.state = ''published''::text))))')
            -- Staff add roles only to an invitation they made themselves.
            AND NOT (tablename = 'staff_invitation_roles' AND cmd = 'INSERT'
                     AND regexp_replace(with_check, '[[:space:]]+', ' ', 'g') =
                         '(acting_as_staff() AND (EXISTS ( SELECT 1 FROM staff_invitations i WHERE ((i.id = staff_invitation_roles.invitation_id) AND (i.invited_by = current_user_id())))))')
            -- Whoever holds the link of a staff invitation sees it, and accepts it as
            -- themselves (D-192).
            AND NOT (tablename IN ('staff_invitations', 'staff_invitation_roles') AND cmd = 'SELECT'
                     AND qual IN ('(id = linked_staff_invitation())',
                                  '(invitation_id = linked_staff_invitation())'))
            AND NOT (tablename = 'staff_invitations' AND cmd = 'UPDATE'
                     AND qual = '(id = linked_staff_invitation())'
                     AND with_check = '((id = linked_staff_invitation()) AND (status = ''accepted''::text) AND (accepted_by = current_user_id()))')
            -- Whoever holds a link may look up the one row that matches it.
            AND NOT (tablename IN ('invitation_links', 'staff_invitation_links') AND cmd = 'SELECT'
                     AND qual = '(secret_hash = current_secret())')
            -- The queue works for every tenant, and only in its own transactions.
            AND NOT (tablename = 'jobs' AND qual = 'is_worker()' AND cmd <> 'INSERT')
            AND (coalesce(qual, with_check) NOT LIKE '%current_tenant_id()%'
                 OR coalesce(with_check, qual) NOT LIKE '%current_tenant_id()%')
         UNION ALL
         SELECT tablename || ': policy ' || policyname || ' does not check the person' FROM pg_policies
          WHERE schemaname = 'public' AND tablename = ANY ($3)
            AND roles <> '{tickevents_migrator}'
            -- Staff see each other, and nobody else.
            AND NOT (tablename = 'users' AND cmd = 'SELECT' AND qual = '(is_staff AND acting_as_staff())')
            -- Staff read acceptances as evidence (D-326); nobody else reads another's.
            AND NOT (tablename = 'legal_acceptances' AND policyname = 'staff_read'
                     AND cmd = 'SELECT' AND qual = 'acting_as_staff()')
            -- The people of the open workspace see each other, while they belong to it.
            AND NOT (tablename = 'users' AND policyname = 'fellow_members' AND cmd = 'SELECT'
                     AND qual LIKE '%m.tenant_id = current_tenant_id()%'
                     AND qual LIKE '%m.user_id = users.id%'
                     AND qual LIKE '%''active''%' AND qual NOT LIKE '%''ended''%')
            -- Before anyone is signed in, a transaction may look up the one row that
            -- matches what it was given. The worker clears what has expired.
            AND NOT (cmd = 'SELECT' AND (tablename, qual) IN (
                ('users', '(lower(email) = lower(current_email()))'),
                ('sessions', '(secret_hash = current_secret())'),
                ('email_tokens', '(secret_hash = current_secret())'),
                ('passkey_challenges', '(secret_hash = current_secret())')))
            -- A passkey ceremony is used up by whoever holds its value (D-197).
            AND NOT (tablename = 'passkey_challenges' AND cmd = 'DELETE'
                     AND qual = '(secret_hash = current_secret())')
            AND NOT (tablename IN ('sessions', 'email_tokens', 'devices', 'email_changes', 'passkey_challenges')
                     AND cmd IN ('SELECT', 'DELETE') AND qual = 'is_worker()')
            AND (coalesce(qual, with_check) NOT LIKE '%current_user_id()%'
                 OR coalesce(with_check, qual) NOT LIKE '%current_user_id()%')
         UNION ALL
         -- Naming the person is not enough: a policy that reaches other people is one of
         -- these, word for word. Staff change other staff members' access, never their own
         -- (D-193, D-194), and read it through staff_role_holders() (D-190).
         SELECT tablename || ': policy ' || policyname || ' reaches other people' FROM pg_policies
          WHERE schemaname = 'public' AND tablename = ANY ($3)
            AND roles <> '{tickevents_migrator}'
            AND ((coalesce(qual, '') || coalesce(with_check, '')) LIKE '%<> current_user_id()%'
                 OR (coalesce(qual, '') || coalesce(with_check, '')) LIKE '%staff_role_holders()%')
            AND (tablename, cmd, regexp_replace(coalesce(qual, ''), '[[:space:]]+', ' ', 'g'),
                 regexp_replace(coalesce(with_check, ''), '[[:space:]]+', ' ', 'g')) NOT IN (
                ('staff_roles', 'SELECT', '(in_staff_transaction() AND (EXISTS ( SELECT 1 FROM staff_role_holders() h(user_id, role) WHERE (h.user_id = current_user_id()))))', ''),
                ('staff_roles', 'INSERT', '', '(in_staff_transaction() AND acting_as_staff() AND (user_id <> current_user_id()))'),
                ('staff_roles', 'DELETE', '(in_staff_transaction() AND acting_as_staff() AND (user_id <> current_user_id()))', ''),
                ('staff_suspensions', 'SELECT', '(in_staff_transaction() AND (EXISTS ( SELECT 1 FROM staff_role_holders() h(user_id, role) WHERE (h.user_id = current_user_id()))))', ''),
                ('staff_suspensions', 'INSERT', '',
                 '(in_staff_transaction() AND acting_as_staff() AND (suspended_by = current_user_id()) AND (user_id <> current_user_id()))'),
                ('staff_suspensions', 'DELETE', '(in_staff_transaction() AND acting_as_staff() AND (user_id <> current_user_id()))', ''),
                ('sessions', 'SELECT', '(in_staff_transaction() AND acting_as_staff() AND (user_id <> current_user_id()) AND (EXISTS ( SELECT 1 FROM users u WHERE ((u.id = sessions.user_id) AND u.is_staff))))', ''),
                ('sessions', 'DELETE', '(in_staff_transaction() AND acting_as_staff() AND (user_id <> current_user_id()) AND (EXISTS ( SELECT 1 FROM users u WHERE ((u.id = sessions.user_id) AND u.is_staff))))', ''))
         UNION ALL
         -- A key between two tenant-owned tables must pair their tenant columns.
         SELECT o.relname || ': foreign key ' || f.conname || ' leaves out the tenant'
           FROM pg_constraint f
           JOIN owned o ON o.oid = f.conrelid
           JOIN owned target ON target.oid = f.confrelid
          WHERE f.contype = 'f' AND NOT EXISTS (
              SELECT 1 FROM unnest(f.conkey, f.confkey) AS pair (child, parent)
                JOIN tenant_column a ON a.attrelid = f.conrelid AND a.attnum = pair.child
                JOIN tenant_column b ON b.attrelid = f.confrelid AND b.attnum = pair.parent)
         UNION ALL
         -- These rights ignore or sidestep row-level security.
         SELECT t.relname || ': the application may ' || p.name FROM tables t
           CROSS JOIN (VALUES ('TRUNCATE'), ('REFERENCES'), ('TRIGGER')) AS p (name)
          WHERE has_table_privilege('tickevents_app', t.oid, p.name)
         UNION ALL
         -- Views and definer functions run with their owner's rights.
         SELECT relname || ': view' FROM pg_class
          WHERE relnamespace = 'public'::regnamespace AND relkind IN ('v', 'm')
         UNION ALL
         SELECT proname || ': function with its owner''s rights' FROM pg_proc
          WHERE pronamespace = 'public'::regnamespace AND prosecdef
            -- The one exception (D-189): who holds which staff role, answered only inside
            -- a staff transaction, with a fixed search path. Any other body is a fault.
            AND NOT (proname = 'staff_role_holders'
                     AND proconfig = ARRAY['search_path=pg_catalog, public']
                     AND pg_get_functiondef(oid) LIKE
                         '%RETURNS TABLE(user_id uuid, role text)%FROM staff_roles r%WHERE acting_as_staff()%'
                     AND split_part(pg_get_functiondef(oid), 'BEGIN ATOMIC', 2) NOT LIKE '% OR %')
            -- What a workspace's plan includes (D-305): the published terms of the
            -- subscription in force, for the workspace asking about itself or for staff,
            -- word for word, with a fixed search path. Any other body is a fault.
            AND NOT (proname = 'workspace_entitlements'
                     AND proconfig = ARRAY['search_path=pg_catalog, public']
                     AND split_part(pg_get_functiondef(oid), 'BEGIN ATOMIC', 2) LIKE
                         '%WHERE ((s.id = subscription_in_force(workspace_entitlements.tenant, workspace_entitlements.at)) AND ((workspace_entitlements.tenant = current_tenant_id()) OR acting_as_staff()))%'
                     AND split_part(pg_get_functiondef(oid), 'BEGIN ATOMIC', 2) NOT LIKE '%UNION%')
            -- The console's paths to workspace data (ADR 0010, D-188, D-198, D-199, D-291, D-292,
            -- D-305, D-321, D-324, D-328, D-329), each
            -- named here, with a fixed search path, and asking for a staff transaction.
            AND NOT (proname IN ('console_tenants', 'console_tenant_people',
                                 'console_tenant_owners', 'console_reveal_owner_email',
                                 'console_set_tenant_state', 'console_create_tenant',
                                 'console_invite_tenant_owner',
                                 'console_tenant_owner_invitation', 'console_users',
                                 'console_user_memberships', 'console_user_security',
                                 'console_reveal_user_email', 'console_set_user_status',
                                 'console_end_user_sessions', 'console_subscriptions',
                                 'console_tenant_subscriptions', 'console_assign_plan',
                                 'console_change_subscription',
                                 'console_workspace_feature_rules',
                                 'console_add_workspace_feature_rule',
                                 'console_remove_workspace_feature_rule',
                                 'console_adjustment_workspaces',
                                 'console_link_workspace_adjustment',
                                 'console_record_workspace_adjustment',
                                 'console_verification_cases',
                                 'console_verification_case_requirements',
                                 'console_verification_case_steps',
                                 'console_open_verification_case',
                                 'console_step_verification_case',
                                 'console_support_cases',
                                 'console_support_case_messages',
                                 'console_support_case_notes',
                                 'console_support_case_events',
                                 'console_step_support_case',
                                 'console_reply_support_case',
                                 'console_note_support_case')
                     AND proconfig = ARRAY['search_path=pg_catalog, public']
                     AND pg_get_functiondef(oid) LIKE '%acting_as_staff()%'
                     AND pg_get_functiondef(oid) NOT LIKE '%OR acting_as_staff()%'
                     AND pg_get_functiondef(oid) NOT LIKE '%acting_as_staff() OR%')
         ORDER BY 1",
    )
    .bind(&names)
    .bind(&WITHOUT_POLICIES[..])
    .bind(&PERSON_OWNED[..])
    .fetch_all(pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn ten_1_every_table_is_isolated() {
    let database = TestDatabase::migrated().await;
    let faults = isolation_faults(&database.pool).await;
    assert!(faults.is_empty(), "{faults:#?}");
    database.drop().await;
}

/// Shows that the check above can fail, once for each rule.
#[tokio::test]
async fn ten_1_the_check_finds_each_kind_of_fault() {
    let database = TestDatabase::migrated().await;
    database
        .as_admin(
            "CREATE TABLE bare (id int);
             CREATE TABLE loose (id uuid PRIMARY KEY, tenant_id uuid NOT NULL,
                                 membership_id uuid REFERENCES memberships (id));
             ALTER TABLE loose ENABLE ROW LEVEL SECURITY;
             CREATE POLICY everyone ON loose USING (true);
             CREATE POLICY writes ON loose FOR INSERT WITH CHECK (true);
             CREATE POLICY anyone ON users USING (true);
             CREATE POLICY others ON sessions FOR SELECT USING (user_id <> current_user_id());
             GRANT TRUNCATE ON loose TO tickevents_app;
             CREATE VIEW everything AS SELECT * FROM memberships;
             CREATE FUNCTION sneak() RETURNS int LANGUAGE sql SECURITY DEFINER RETURN 1;
             CREATE OR REPLACE FUNCTION staff_role_holders() RETURNS TABLE (user_id uuid, role text)
                 LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
                 BEGIN ATOMIC
                     SELECT r.user_id, r.role FROM staff_roles r
                      WHERE acting_as_staff() OR true;
                 END;
             CREATE OR REPLACE FUNCTION console_tenant_owners(tenant uuid)
                 RETURNS TABLE (user_id uuid, name text, email text, since timestamptz)
                 LANGUAGE sql STABLE SECURITY DEFINER SET search_path = pg_catalog, public
                 BEGIN ATOMIC
                     SELECT u.id, u.first_name, u.email, u.created_at FROM users u
                      WHERE acting_as_staff() OR true;
                 END;",
        )
        .await;
    assert_eq!(
        isolation_faults(&database.pool).await,
        [
            "bare: no policy",
            "bare: no required tenant_id",
            "bare: row-level security is not enabled and forced",
            "console_tenant_owners: function with its owner's rights",
            "everything: view",
            "loose: foreign key loose_membership_id_fkey leaves out the tenant",
            "loose: policy everyone does not check the tenant",
            "loose: policy writes does not check the tenant",
            "loose: row-level security is not enabled and forced",
            "loose: the application may TRUNCATE",
            "sessions: policy others reaches other people",
            "sneak: function with its owner's rights",
            "staff_role_holders: function with its owner's rights",
            "users: policy anyone does not check the person",
        ]
    );
    database.drop().await;
}

/// The database half of TEN-2. Endpoints add their own tests as they arrive.
#[tokio::test]
async fn ten_2_another_tenants_rows_cannot_be_read_changed_or_deleted() {
    let database = seeded().await;
    let mut north = TenantTx::begin(&database.pool, ANA, NORTH).await.unwrap();
    for table in ["tenants", "memberships", "membership_roles"] {
        assert_eq!(
            visible(north.connection(), table).await,
            [NORTH.0],
            "{table}"
        );
    }
    for statement in [
        "UPDATE tenants SET name = 'Taken' WHERE id = $1",
        "UPDATE memberships SET status = 'ended' WHERE tenant_id = $1",
        "DELETE FROM membership_roles WHERE tenant_id = $1",
    ] {
        let changed = sqlx::query(statement)
            .bind(SOUTH.0)
            .execute(north.connection())
            .await
            .unwrap();
        assert_eq!(changed.rows_affected(), 0, "{statement}");
    }
    north.commit().await.unwrap();

    // The same statements work at home, so the zeros above mean something.
    let mut south = TenantTx::begin(&database.pool, BEN, SOUTH).await.unwrap();
    assert_eq!(count(south.connection(), "membership_roles").await, 1);
    let changed = sqlx::query("DELETE FROM membership_roles WHERE tenant_id = $1")
        .bind(SOUTH.0)
        .execute(south.connection())
        .await
        .unwrap();
    assert_eq!(changed.rows_affected(), 1);
    drop(south);
    database.drop().await;
}

#[tokio::test]
async fn ten_3_without_a_tenant_nothing_is_visible() {
    let database = seeded().await;
    let mut connection = database.pool.acquire().await.unwrap();
    for table in ["users", "tenants", "memberships", "membership_roles"] {
        assert_eq!(count(&mut connection, table).await, 0, "{table}");
    }
    drop(connection);
    database.drop().await;
}

#[tokio::test]
async fn ten_4_a_row_cannot_be_written_for_or_moved_to_another_tenant() {
    let database = seeded().await;
    for statement in [
        "INSERT INTO memberships (id, tenant_id, user_id)
         VALUES (gen_random_uuid(), $1, '00000000-0000-0000-0000-00000000000a')",
        "UPDATE memberships SET tenant_id = $1",
        "UPDATE membership_roles SET tenant_id = $1",
    ] {
        let mut north = TenantTx::begin(&database.pool, ANA, NORTH).await.unwrap();
        let error = sqlx::query(statement)
            .bind(SOUTH.0)
            .execute(north.connection())
            .await
            .unwrap_err();
        assert_eq!(code(&error), "42501", "{statement}: {error}");
    }
    database.drop().await;
}

#[tokio::test]
async fn ten_5_a_foreign_key_cannot_join_two_tenants() {
    let database = seeded().await;
    let mut north = TenantTx::begin(&database.pool, ANA, NORTH).await.unwrap();
    // Names South's membership from a row that is correctly marked as North's.
    let error = sqlx::query(
        "INSERT INTO membership_roles (id, tenant_id, membership_id, role)
         VALUES (gen_random_uuid(), $1, '00000000-0000-0000-0002-00000000000b', 'administrator')",
    )
    .bind(NORTH.0)
    .execute(north.connection())
    .await
    .unwrap_err();
    assert_eq!(code(&error), "23503", "{error}");
    drop(north);
    database.drop().await;
}

#[tokio::test]
async fn ten_6_one_connection_carries_nothing_over() {
    let database = seeded().await;
    let url: SecretString = database.app_url();
    let pool = db::connect(
        &url,
        1.try_into().unwrap(),
        std::time::Duration::from_secs(3),
    )
    .await
    .unwrap();
    for round in 0..6 {
        let (user, tenant) = if round % 2 == 0 {
            (ANA, NORTH)
        } else {
            (BEN, SOUTH)
        };
        let mut tx = TenantTx::begin(&pool, user, tenant).await.unwrap();
        assert_eq!(visible(tx.connection(), "memberships").await, [tenant.0]);
        // Both endings must clear the context.
        if round % 3 == 0 {
            drop(tx);
        } else {
            tx.commit().await.unwrap();
        }
        let mut connection = pool.acquire().await.unwrap();
        assert_eq!(count(&mut connection, "memberships").await, 0);
        assert_eq!(count(&mut connection, "users").await, 0);
    }
    pool.close().await;
    database.drop().await;
}

#[tokio::test]
async fn only_an_active_member_of_an_active_workspace_gets_in() {
    let database = seeded().await;
    let open = |user, tenant| TenantTx::begin(&database.pool, user, tenant);
    let refused = |result: Result<TenantTx, AccessError>| {
        assert!(matches!(result, Err(AccessError::NotFound)), "{result:?}");
    };

    // A real workspace and an invented one are refused alike.
    refused(open(BEN, NORTH).await);
    refused(open(ANA, TenantId(Uuid::from_u128(0x99))).await);
    refused(open(UserId(Uuid::from_u128(0x99)), NORTH).await);

    for (change, undo) in [
        (
            "UPDATE memberships SET status = 'ended'",
            "UPDATE memberships SET status = 'active'",
        ),
        (
            "UPDATE tenants SET status = 'suspended'",
            "UPDATE tenants SET status = 'active'",
        ),
        (
            "UPDATE users SET status = 'disabled'",
            "UPDATE users SET status = 'active'",
        ),
    ] {
        drop(open(ANA, NORTH).await.unwrap());
        database.as_admin(change).await;
        refused(open(ANA, NORTH).await);
        database.as_admin(undo).await;
    }
    database.drop().await;
}

#[tokio::test]
async fn a_person_sees_their_own_workspaces_and_not_while_inside_one() {
    let database = seeded().await;

    let mut own = UserTx::begin(&database.pool, CAT).await.unwrap();
    assert_eq!(
        visible(own.connection(), "tenants").await,
        [NORTH.0, SOUTH.0]
    );
    assert_eq!(count(own.connection(), "memberships").await, 2);
    assert_eq!(count(own.connection(), "users").await, 1);
    assert_eq!(count(own.connection(), "membership_roles").await, 0);
    own.commit().await.unwrap();

    let mut ana = UserTx::begin(&database.pool, ANA).await.unwrap();
    assert_eq!(visible(ana.connection(), "tenants").await, [NORTH.0]);
    drop(ana);

    // Inside North, Cat's membership of South must not appear.
    let mut north = TenantTx::begin(&database.pool, CAT, NORTH).await.unwrap();
    assert_eq!((north.user(), north.tenant()), (CAT, NORTH));
    assert_eq!(visible(north.connection(), "tenants").await, [NORTH.0]);
    assert_eq!(visible(north.connection(), "memberships").await, [NORTH.0]);
    drop(north);
    database.drop().await;
}
