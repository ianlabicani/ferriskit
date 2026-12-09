/// The permissions AccessControl itself checks. The bootstrap creates each one protected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SystemPermission {
    ManageRoles,
    ManagePermissions,
    AssignPermissions,
    AssignRoles,
}

impl SystemPermission {
    pub const ALL: [Self; 4] = [
        Self::ManageRoles,
        Self::ManagePermissions,
        Self::AssignPermissions,
        Self::AssignRoles,
    ];

    pub const fn name(self) -> &'static str {
        match self {
            Self::ManageRoles => "manage roles resource",
            Self::ManagePermissions => "manage permissions resource",
            Self::AssignPermissions => "assign permissions",
            Self::AssignRoles => "assign roles",
        }
    }
}

/// The protected role that holds every system permission.
pub const SUPER_ADMIN: &str = "super-admin";
