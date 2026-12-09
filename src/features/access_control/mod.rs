//! Roles and permissions: FerrisKit's canonical feature. See `.ai/rules/features/access-control.md`.

mod models;

pub use models::{Permission, PermissionFactory, Role, RoleFactory};
