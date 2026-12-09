//! Roles and permissions: FerrisKit's canonical feature. See `.ai/rules/features/access-control.md`.

mod actions;
mod actor;
mod errors;
mod models;
mod system;

pub use actions::BootstrapAccessControlAction;
pub use actor::Actor;
pub use errors::AccessControlError;
pub use models::{
    Permission, PermissionFactory, Role, RoleFactory, ensure_protection_is_bootstrapped, ensure_protection_is_unchanged,
};
pub use system::{SUPER_ADMIN, SystemPermission};
