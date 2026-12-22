use laravel::errors::Status;

use crate::errors::DomainError;

/// One variant per AccessControl rule. See `.ai/rules/features/access-control.md`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Status)]
pub enum AccessControlError {
    #[error("The protected marker cannot be changed.")]
    #[status(422)]
    ProtectionMarkerCannotBeChanged,

    #[error("The system record \"{0}\" exists but is not protected; protect or remove it, then bootstrap again.")]
    #[status(422)]
    SystemRecordIsNotProtected(String),

    #[error("A protected role cannot be renamed.")]
    #[status(422)]
    ProtectedRoleCannotBeRenamed,

    #[error("A protected permission cannot be renamed.")]
    #[status(422)]
    ProtectedPermissionCannotBeRenamed,

    #[error("A protected role cannot be deleted.")]
    #[status(422)]
    ProtectedRoleCannotBeDeleted,

    #[error("A protected permission cannot be deleted.")]
    #[status(422)]
    ProtectedPermissionCannotBeDeleted,

    #[error("This role is assigned to users; remove it from them first.")]
    #[status(422)]
    RoleIsInUse,

    #[error("This permission is granted to roles; remove it from them first.")]
    #[status(422)]
    PermissionIsInUse,

    #[error("This permission is granted to roles; remove it from them before renaming it.")]
    #[status(422)]
    GrantedPermissionCannotBeRenamed,

    #[error("The last super admin cannot be removed.")]
    #[status(422)]
    LastSuperAdminCannotBeRemoved,

    #[error("You can only add or remove roles whose permissions you hold.")]
    #[status(422)]
    RoleExceedsActorPermissions,

    #[error("A protected account cannot be deleted.")]
    #[status(422)]
    ProtectedAccountCannotBeDeleted,
}

impl DomainError for AccessControlError {
    fn field(&self) -> &'static str {
        match self {
            Self::ProtectionMarkerCannotBeChanged => "is_protected",
            Self::SystemRecordIsNotProtected(_) => "access_control",
            Self::ProtectedRoleCannotBeRenamed
            | Self::ProtectedPermissionCannotBeRenamed
            | Self::GrantedPermissionCannotBeRenamed => "name",
            Self::ProtectedRoleCannotBeDeleted | Self::RoleIsInUse => "role",
            Self::ProtectedPermissionCannotBeDeleted | Self::PermissionIsInUse => "permission",
            Self::LastSuperAdminCannotBeRemoved | Self::RoleExceedsActorPermissions => "roles",
            Self::ProtectedAccountCannotBeDeleted => "user",
        }
    }
}
