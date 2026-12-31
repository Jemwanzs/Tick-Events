//! The roles of staff and what each allows. Not related to the roles in a workspace.

/// Who does what for the platform (D-140, D-146). Several may be held at once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    PlatformOwner,
    SuperAdministrator,
    OperationsAdministrator,
    SecurityAdministrator,
    FinanceAdministrator,
    SupportAdministrator,
    ComplianceAdministrator,
    PlatformAuditor,
}

impl Role {
    pub const ALL: [Self; 8] = [
        Self::PlatformOwner,
        Self::SuperAdministrator,
        Self::OperationsAdministrator,
        Self::SecurityAdministrator,
        Self::FinanceAdministrator,
        Self::SupportAdministrator,
        Self::ComplianceAdministrator,
        Self::PlatformAuditor,
    ];

    /// As stored. The database refuses any other.
    pub fn key(self) -> &'static str {
        match self {
            Self::PlatformOwner => "platform_owner",
            Self::SuperAdministrator => "super_administrator",
            Self::OperationsAdministrator => "operations_administrator",
            Self::SecurityAdministrator => "security_administrator",
            Self::FinanceAdministrator => "finance_administrator",
            Self::SupportAdministrator => "support_administrator",
            Self::ComplianceAdministrator => "compliance_administrator",
            Self::PlatformAuditor => "platform_auditor",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.key() == key)
    }

    /// Roles that can change staff, settings or security. Giving or taking one, also
    /// by invitation, waits for a second person (D-193).
    pub fn needs_second_person(self) -> bool {
        matches!(
            self,
            Self::PlatformOwner | Self::SuperAdministrator | Self::SecurityAdministrator
        )
    }

    /// The approved map (D-287), one permission at a time as routes check them.
    pub fn allows(self, permission: Permission) -> bool {
        match permission {
            Permission::AuditRead => matches!(
                self,
                Self::PlatformOwner | Self::SecurityAdministrator | Self::PlatformAuditor
            ),
            Permission::ApprovalsReview => matches!(
                self,
                Self::PlatformOwner
                    | Self::SuperAdministrator
                    | Self::SecurityAdministrator
                    | Self::FinanceAdministrator
                    | Self::ComplianceAdministrator
            ),
            Permission::SettingsManage => {
                matches!(self, Self::PlatformOwner | Self::SuperAdministrator)
            }
            Permission::StaffManage => {
                matches!(self, Self::PlatformOwner | Self::SuperAdministrator)
            }
            Permission::StaffRead => matches!(
                self,
                Self::PlatformOwner
                    | Self::SuperAdministrator
                    | Self::SecurityAdministrator
                    | Self::PlatformAuditor
            ),
            // Every role: the register is masked (D-198).
            Permission::TenantsRead => true,
            Permission::TenantsCreate | Permission::TenantsSuspend | Permission::TenantsRestore => {
                matches!(self, Self::PlatformOwner | Self::SuperAdministrator)
            }
            Permission::UsersRead => matches!(
                self,
                Self::PlatformOwner
                    | Self::SuperAdministrator
                    | Self::SecurityAdministrator
                    | Self::SupportAdministrator
                    | Self::PlatformAuditor
            ),
            Permission::UsersRestrict => matches!(
                self,
                Self::PlatformOwner | Self::SuperAdministrator | Self::SecurityAdministrator
            ),
            Permission::UsersReveal => matches!(
                self,
                Self::PlatformOwner | Self::SecurityAdministrator | Self::SupportAdministrator
            ),
            Permission::MarketsManage
            | Permission::MarketsActivate
            | Permission::IntegrationsConfigure => {
                matches!(self, Self::PlatformOwner | Self::SuperAdministrator)
            }
            Permission::FeaturesManage => matches!(
                self,
                Self::PlatformOwner | Self::SuperAdministrator | Self::OperationsAdministrator
            ),
            Permission::PlansRead => matches!(
                self,
                Self::PlatformOwner
                    | Self::SuperAdministrator
                    | Self::FinanceAdministrator
                    | Self::SupportAdministrator
                    | Self::PlatformAuditor
            ),
            Permission::LegalManage
            | Permission::VerificationReview
            | Permission::VerificationApprove => {
                matches!(self, Self::PlatformOwner | Self::ComplianceAdministrator)
            }
            Permission::SupportManage => matches!(
                self,
                Self::PlatformOwner | Self::OperationsAdministrator | Self::SupportAdministrator
            ),
            Permission::PlansCreate
            | Permission::PlansPublish
            | Permission::SubscriptionsManage
            | Permission::DiscountsRequest
            | Permission::DiscountsApprove => {
                matches!(self, Self::PlatformOwner | Self::FinanceAdministrator)
            }
        }
    }
}

/// A right over the platform. One exists only once something checks it, so most of
/// them arrive with the console (P04).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    AuditRead,
    /// Deciding on requests, together with the permission of what they would do.
    ApprovalsReview,
    SettingsManage,
    /// The staff register and what was done to each member's access.
    StaffRead,
    /// Inviting staff, and later changing their roles and suspending them (D-192 to
    /// D-194).
    StaffManage,
    /// The tenant register and Organizer 360, masked.
    TenantsRead,
    /// Setting up a workspace for an organizer, whose owner arrives by invitation
    /// (D-291).
    TenantsCreate,
    /// Suspending a workspace: for security at once, otherwise with a second person
    /// (D-199).
    TenantsSuspend,
    /// Lifting a suspension.
    TenantsRestore,
    /// The register of people, masked (D-292).
    UsersRead,
    /// Restricting and restoring an account, and ending its sessions (D-292).
    UsersRestrict,
    /// A full address, with a reason that is recorded (P04-A6).
    UsersReveal,
    /// Reading and changing the registers of markets, currencies and languages, and
    /// closing a market at once (D-294).
    MarketsManage,
    /// Opening a market further, which waits for a second person (D-294).
    MarketsActivate,
    /// The integration registry. New credentials wait for a second person (D-296).
    IntegrationsConfigure,
    /// Plans and every version of their terms (D-304).
    PlansRead,
    /// Adding plans and editing their drafts.
    PlansCreate,
    /// Publishing a draft, which waits for a second person, and retiring and archiving
    /// versions, at once (D-304).
    PlansPublish,
    /// Reading and changing which plan each workspace is on, and what it includes
    /// (D-305). Nothing is charged.
    SubscriptionsManage,
    /// Feature flags and their rules, changed at once with a reason (D-321). A flag
    /// only switches features off or limits who has them.
    FeaturesManage,
    /// Reading the discount register, asking for a discount and ending one (D-324).
    DiscountsRequest,
    /// Approving a discount, besides reviewing requests (D-324).
    DiscountsApprove,
    /// Legal documents and their versions. Publishing a reviewed draft waits for a
    /// second person (D-325).
    LegalManage,
    /// Reading organizer types and verification requirements, and later the queue of
    /// cases (D-327).
    VerificationReview,
    /// Configuring organizer types and requirements, and later deciding cases (D-327).
    VerificationApprove,
    /// The support queue: replying to people, internal notes, assigning, priority and
    /// status (D-329).
    SupportManage,
}

impl Permission {
    pub const ALL: [Self; 26] = [
        Self::AuditRead,
        Self::ApprovalsReview,
        Self::SettingsManage,
        Self::StaffRead,
        Self::StaffManage,
        Self::TenantsRead,
        Self::TenantsCreate,
        Self::TenantsSuspend,
        Self::TenantsRestore,
        Self::UsersRead,
        Self::UsersRestrict,
        Self::UsersReveal,
        Self::MarketsManage,
        Self::MarketsActivate,
        Self::IntegrationsConfigure,
        Self::PlansRead,
        Self::PlansCreate,
        Self::PlansPublish,
        Self::SubscriptionsManage,
        Self::FeaturesManage,
        Self::DiscountsRequest,
        Self::DiscountsApprove,
        Self::LegalManage,
        Self::VerificationReview,
        Self::VerificationApprove,
        Self::SupportManage,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::AuditRead => "platform.audit.read",
            Self::ApprovalsReview => "platform.approvals.review",
            Self::SettingsManage => "platform.settings.manage",
            Self::StaffRead => "platform.staff.read",
            Self::StaffManage => "platform.staff.manage",
            Self::TenantsRead => "platform.tenants.read",
            Self::TenantsCreate => "platform.tenants.create",
            Self::TenantsSuspend => "platform.tenants.suspend",
            Self::TenantsRestore => "platform.tenants.restore",
            Self::UsersRead => "platform.users.read",
            Self::UsersRestrict => "platform.users.restrict",
            Self::UsersReveal => "platform.users.reveal",
            Self::MarketsManage => "platform.markets.manage",
            Self::MarketsActivate => "platform.markets.activate",
            Self::IntegrationsConfigure => "platform.integrations.configure",
            Self::PlansRead => "platform.plans.read",
            Self::PlansCreate => "platform.plans.create",
            Self::PlansPublish => "platform.plans.publish",
            Self::SubscriptionsManage => "platform.subscriptions.manage",
            Self::FeaturesManage => "platform.features.manage",
            Self::DiscountsRequest => "platform.discounts.request",
            Self::DiscountsApprove => "platform.discounts.approve",
            Self::LegalManage => "platform.legal.manage",
            Self::VerificationReview => "platform.verification.review",
            Self::VerificationApprove => "platform.verification.approve",
            Self::SupportManage => "platform.support.manage",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Permission, Role};

    /// Who holds each permission, in the order of [`Role::ALL`]: the table of D-287.
    #[test]
    fn the_map_is_the_approved_one() {
        let holders = |permission| Role::ALL.map(|role| role.allows(permission));
        let o = true;
        let x = false;
        assert_eq!(holders(Permission::AuditRead), [o, x, x, o, x, x, x, o]);
        assert_eq!(
            holders(Permission::ApprovalsReview),
            [o, o, x, o, o, x, o, x]
        );
        assert_eq!(
            holders(Permission::SettingsManage),
            [o, o, x, x, x, x, x, x]
        );
        assert_eq!(holders(Permission::StaffRead), [o, o, x, o, x, x, x, o]);
        assert_eq!(holders(Permission::StaffManage), [o, o, x, x, x, x, x, x]);
        assert_eq!(holders(Permission::TenantsRead), [o, o, o, o, o, o, o, o]);
        assert_eq!(holders(Permission::TenantsCreate), [o, o, x, x, x, x, x, x]);
        assert_eq!(
            holders(Permission::TenantsSuspend),
            [o, o, x, x, x, x, x, x]
        );
        assert_eq!(
            holders(Permission::TenantsRestore),
            [o, o, x, x, x, x, x, x]
        );
        assert_eq!(holders(Permission::UsersRead), [o, o, x, o, x, o, x, o]);
        assert_eq!(holders(Permission::UsersRestrict), [o, o, x, o, x, x, x, x]);
        assert_eq!(holders(Permission::UsersReveal), [o, x, x, o, x, o, x, x]);
        assert_eq!(holders(Permission::MarketsManage), [o, o, x, x, x, x, x, x]);
        assert_eq!(
            holders(Permission::MarketsActivate),
            [o, o, x, x, x, x, x, x]
        );
        assert_eq!(
            holders(Permission::IntegrationsConfigure),
            [o, o, x, x, x, x, x, x]
        );
        assert_eq!(holders(Permission::PlansRead), [o, o, x, x, o, o, x, o]);
        assert_eq!(holders(Permission::PlansCreate), [o, x, x, x, o, x, x, x]);
        assert_eq!(holders(Permission::PlansPublish), [o, x, x, x, o, x, x, x]);
        assert_eq!(
            holders(Permission::SubscriptionsManage),
            [o, x, x, x, o, x, x, x]
        );
        assert_eq!(
            holders(Permission::FeaturesManage),
            [o, o, o, x, x, x, x, x]
        );
        assert_eq!(
            holders(Permission::DiscountsRequest),
            [o, x, x, x, o, x, x, x]
        );
        assert_eq!(
            holders(Permission::DiscountsApprove),
            [o, x, x, x, o, x, x, x]
        );
        assert_eq!(holders(Permission::LegalManage), [o, x, x, x, x, x, o, x]);
        assert_eq!(
            holders(Permission::VerificationReview),
            [o, x, x, x, x, x, o, x]
        );
        assert_eq!(
            holders(Permission::VerificationApprove),
            [o, x, x, x, x, x, o, x]
        );
        assert_eq!(holders(Permission::SupportManage), [o, x, o, x, x, o, x, x]);
    }

    /// D-193: the roles that can change staff, settings or security.
    #[test]
    fn three_roles_need_a_second_person() {
        let needing: Vec<_> = Role::ALL
            .into_iter()
            .filter(|role| role.needs_second_person())
            .collect();
        assert_eq!(
            needing,
            [
                Role::PlatformOwner,
                Role::SuperAdministrator,
                Role::SecurityAdministrator
            ]
        );
        for role in Role::ALL {
            assert_eq!(Role::from_key(role.key()), Some(role));
        }
        assert_eq!(Role::from_key("ruler"), None);
    }
}
