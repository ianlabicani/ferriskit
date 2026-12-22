//! What the MCP tools answer with. Each field is also in its tool's `output()`, which
//! `tests/mcp/` compares.

use laravel::pagination::Paginator;
use laravel::str::Uuid;
use serde::Serialize;

use crate::features::access_control::{Permission, Role};
use crate::models::User;

#[derive(Serialize)]
pub struct AppInfo {
    pub name: String,
    pub signed_in_server_url: String,
}

#[derive(Serialize)]
pub struct Profile {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub email_verified: bool,
}

impl From<&User> for Profile {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            email_verified: user.email_verified_at.is_some(),
        }
    }
}

#[derive(Serialize)]
pub struct Named {
    pub id: Uuid,
    pub name: String,
}

impl From<&Role> for Named {
    fn from(role: &Role) -> Self {
        Self {
            id: role.id,
            name: role.name.clone(),
        }
    }
}

impl From<&Permission> for Named {
    fn from(permission: &Permission) -> Self {
        Self {
            id: permission.id,
            name: permission.name.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct PageInfo {
    pub current_page: u64,
    pub last_page: u64,
    pub total: u64,
}

impl<T> From<&Paginator<T>> for PageInfo {
    fn from(page: &Paginator<T>) -> Self {
        Self {
            current_page: page.current_page(),
            last_page: page.last_page(),
            total: page.total(),
        }
    }
}

#[derive(Serialize)]
pub struct RoleList {
    pub roles: Vec<RoleRecord>,
    pub pagination: PageInfo,
}

#[derive(Serialize)]
pub struct RoleRecord {
    pub id: Uuid,
    pub name: String,
    pub is_protected: bool,
    pub permissions_count: u64,
    pub users_count: u64,
}

impl From<&Role> for RoleRecord {
    fn from(role: &Role) -> Self {
        Self {
            id: role.id,
            name: role.name.clone(),
            is_protected: role.is_protected,
            permissions_count: role.permissions.count(),
            users_count: role.users.count(),
        }
    }
}

/// A role with its permissions by name, which the Query must have loaded.
#[derive(Serialize)]
pub struct RoleDetails {
    pub id: Uuid,
    pub name: String,
    pub is_protected: bool,
    pub permissions: Vec<Named>,
}

impl From<&Role> for RoleDetails {
    fn from(role: &Role) -> Self {
        let mut permissions: Vec<Named> = role.permissions.iter().map(Named::from).collect();
        permissions.sort_by(|one, other| one.name.cmp(&other.name));
        Self {
            id: role.id,
            name: role.name.clone(),
            is_protected: role.is_protected,
            permissions,
        }
    }
}

#[derive(Serialize)]
pub struct PermissionList {
    pub permissions: Vec<PermissionRecord>,
    pub pagination: PageInfo,
}

#[derive(Serialize)]
pub struct PermissionRecord {
    pub id: Uuid,
    pub name: String,
    pub is_protected: bool,
    pub roles_count: u64,
}

impl From<&Permission> for PermissionRecord {
    fn from(permission: &Permission) -> Self {
        Self {
            id: permission.id,
            name: permission.name.clone(),
            is_protected: permission.is_protected,
            roles_count: permission.roles.count(),
        }
    }
}

#[derive(Serialize)]
pub struct UserList {
    pub users: Vec<UserRecord>,
    pub pagination: PageInfo,
}

#[derive(Serialize)]
pub struct UserRecord {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub email_verified: bool,
    pub is_protected: bool,
    pub roles: Vec<Named>,
}

impl From<&User> for UserRecord {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            email_verified: user.email_verified_at.is_some(),
            is_protected: user.is_protected,
            roles: user
                .roles
                .try_loaded()
                .map(|roles| roles.iter().map(Named::from).collect())
                .unwrap_or_default(),
        }
    }
}

#[derive(Serialize)]
pub struct DeletedRole {
    pub deleted_role_id: Uuid,
    pub deleted_role_name: String,
}
