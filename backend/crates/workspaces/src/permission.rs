//! Permissions and the default roles. Code checks permissions, never roles.

/// One named action. A name exists only once something checks it, so the list
/// grows with the features. The database refuses any other (`is_permission`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Permission {
    SettingsUpdate,
    RolesRead,
    RolesCreate,
    RolesUpdate,
    RolesAssign,
    MembersRead,
    MembersInvite,
    /// Suspending, and restoring as well.
    MembersSuspend,
    MembersRevoke,
    AuditRead,
    SecurityRead,
    SecurityUpdate,
}

impl Permission {
    pub const ALL: [Self; 12] = [
        Self::SettingsUpdate,
        Self::RolesRead,
        Self::RolesCreate,
        Self::RolesUpdate,
        Self::RolesAssign,
        Self::MembersRead,
        Self::MembersInvite,
        Self::MembersSuspend,
        Self::MembersRevoke,
        Self::AuditRead,
        Self::SecurityRead,
        Self::SecurityUpdate,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::SettingsUpdate => "tenant.settings.update",
            Self::RolesRead => "tenant.roles.read",
            Self::RolesCreate => "tenant.roles.create",
            Self::RolesUpdate => "tenant.roles.update",
            Self::RolesAssign => "tenant.roles.assign",
            Self::MembersRead => "tenant.members.read",
            Self::MembersInvite => "tenant.members.invite",
            Self::MembersSuspend => "tenant.members.suspend",
            Self::MembersRevoke => "tenant.members.revoke",
            Self::AuditRead => "tenant.audit.read",
            Self::SecurityRead => "tenant.security.read",
            Self::SecurityUpdate => "tenant.security.update",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|one| one.name() == name)
    }

    /// Whether using it changes something. An archived workspace allows no change.
    pub(crate) fn changes(self) -> bool {
        match self {
            Self::RolesRead | Self::MembersRead | Self::AuditRead | Self::SecurityRead => false,
            Self::SettingsUpdate
            | Self::RolesCreate
            | Self::RolesUpdate
            | Self::RolesAssign
            | Self::MembersInvite
            | Self::MembersSuspend
            | Self::MembersRevoke
            | Self::SecurityUpdate => true,
        }
    }

    /// Whether using it decides who is in, what they may do, or how the workspace is
    /// protected. A session left open must not be enough for that, so the person
    /// confirms who they are first.
    pub(crate) fn is_sensitive(self) -> bool {
        match self {
            Self::SettingsUpdate
            | Self::RolesRead
            | Self::MembersRead
            | Self::AuditRead
            | Self::SecurityRead => false,
            Self::RolesCreate
            | Self::RolesUpdate
            | Self::RolesAssign
            | Self::MembersInvite
            | Self::MembersSuspend
            | Self::MembersRevoke
            | Self::SecurityUpdate => true,
        }
    }
}

/// The roles every workspace has (D-139). Most have no permissions yet, because
/// what they are for is not built.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum DefaultRole {
    Owner,
    Administrator,
    EventManager,
    FinanceManager,
    MarketingManager,
    EventOperationsOfficer,
    Support,
    AdmissionSupervisor,
    ScannerAgent,
    Auditor,
}

impl DefaultRole {
    pub const ALL: [Self; 10] = [
        Self::Owner,
        Self::Administrator,
        Self::EventManager,
        Self::FinanceManager,
        Self::MarketingManager,
        Self::EventOperationsOfficer,
        Self::Support,
        Self::AdmissionSupervisor,
        Self::ScannerAgent,
        Self::Auditor,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Administrator => "administrator",
            Self::EventManager => "event_manager",
            Self::FinanceManager => "finance_manager",
            Self::MarketingManager => "marketing_manager",
            Self::EventOperationsOfficer => "event_operations_officer",
            Self::Support => "support",
            Self::AdmissionSupervisor => "admission_supervisor",
            Self::ScannerAgent => "scanner_agent",
            Self::Auditor => "auditor",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|role| role.key() == key)
    }

    pub fn permissions(self) -> &'static [Permission] {
        match self {
            Self::Owner | Self::Administrator => &Permission::ALL,
            Self::EventManager
            | Self::FinanceManager
            | Self::MarketingManager
            | Self::EventOperationsOfficer
            | Self::Support
            | Self::AdmissionSupervisor
            | Self::ScannerAgent
            | Self::Auditor => &[],
        }
    }

    /// Only an owner may give, take or change these, or touch a member who has one.
    pub(crate) fn is_senior(self) -> bool {
        matches!(self, Self::Owner | Self::Administrator)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_keys_are_unique_and_found_again() {
        for permission in Permission::ALL {
            assert_eq!(Permission::from_name(permission.name()), Some(permission));
        }
        for role in DefaultRole::ALL {
            assert_eq!(DefaultRole::from_key(role.key()), Some(role));
        }
        assert_eq!(Permission::from_name("payments.refund.approve"), None);
        assert_eq!(DefaultRole::from_key("admin"), None);
    }
}
