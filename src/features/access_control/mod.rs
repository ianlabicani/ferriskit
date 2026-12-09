//! Roles and permissions: FerrisKit's canonical feature. See `.ai/rules/features/access-control.md`.

mod errors;
mod models;

pub use errors::AccessControlError;
pub use models::{Permission, PermissionFactory, Role, RoleFactory};
