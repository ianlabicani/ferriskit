use laravel::str::Uuid;
use serde::Serialize;
use ts_rs::TS;

use crate::features::access_control::Role;
use crate::http::props::PaginationProps;
use crate::models::User;

/// Every role ability on this page is the one the page itself needs (`assign roles`), so it sends
/// no `can`.
#[derive(Serialize, TS)]
pub struct UserRoleIndexProps {
    pub users: Vec<UserRoleRow>,
    pub pagination: PaginationProps,
    pub roles: Vec<AssignableRole>,
    pub filters: UserFilters,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UserRoleRow {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub role_ids: Vec<Uuid>,
}

#[derive(Serialize, TS)]
pub struct AssignableRole {
    pub id: Uuid,
    pub name: String,
}

#[derive(Serialize, TS)]
pub struct UserFilters {
    pub search: Option<String>,
    pub role: Option<Uuid>,
}

impl From<&User> for UserRoleRow {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            role_ids: user
                .roles
                .try_loaded()
                .map(|roles| roles.iter().map(|role| role.id).collect())
                .unwrap_or_default(),
        }
    }
}

impl From<&Role> for AssignableRole {
    fn from(role: &Role) -> Self {
        Self {
            id: role.id,
            name: role.name.clone(),
        }
    }
}
