//! Who may manage roles and permissions. Policies check permissions, never role names; see
//! `.ai/rules/policies.md`. Every ability here depends only on the user's permissions, so they
//! take no record and a page computes them once.

use laravel::auth::policy;

use super::models::{Permission, Role};
use super::system::SystemPermission::{self, AssignPermissions, AssignRoles, ManagePermissions, ManageRoles};
use crate::models::User;

pub struct RolePolicy;

#[policy]
impl RolePolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(has_permission(user, ManageRoles).await? || has_permission(user, AssignPermissions).await?)
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        has_permission(user, ManageRoles).await
    }

    pub async fn update(user: &User) -> laravel::Result<bool> {
        has_permission(user, ManageRoles).await
    }

    pub async fn delete(user: &User) -> laravel::Result<bool> {
        has_permission(user, ManageRoles).await
    }

    pub async fn assign_permissions(user: &User) -> laravel::Result<bool> {
        has_permission(user, AssignPermissions).await
    }

    pub async fn assign_to_users(user: &User) -> laravel::Result<bool> {
        has_permission(user, AssignRoles).await
    }
}

pub struct PermissionPolicy;

#[policy]
impl PermissionPolicy {
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        has_permission(user, ManagePermissions).await
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        has_permission(user, ManagePermissions).await
    }

    pub async fn update(user: &User) -> laravel::Result<bool> {
        has_permission(user, ManagePermissions).await
    }

    pub async fn delete(user: &User) -> laravel::Result<bool> {
        has_permission(user, ManagePermissions).await
    }
}

/// Whether any of `user`'s roles grants `permission`.
pub async fn has_permission(user: &User, permission: SystemPermission) -> laravel::Result<bool> {
    user.roles()
        .query()
        .has_where(Role::permissions, Permission::name.eq(permission.name()))
        .exists()
        .await
}
