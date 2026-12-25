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
            Permission::StaffRead => matches!(
                self,
                Self::PlatformOwner
                    | Self::SuperAdministrator
                    | Self::SecurityAdministrator
                    | Self::PlatformAuditor
            ),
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
}

impl Permission {
    pub const ALL: [Self; 4] = [
        Self::AuditRead,
        Self::ApprovalsReview,
        Self::SettingsManage,
        Self::StaffRead,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::AuditRead => "platform.audit.read",
            Self::ApprovalsReview => "platform.approvals.review",
            Self::SettingsManage => "platform.settings.manage",
            Self::StaffRead => "platform.staff.read",
        }
    }
}
