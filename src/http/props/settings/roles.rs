use laravel::str::Uuid;
use serde::Serialize;
use ts_rs::TS;

use crate::features::access_control::Role;
use crate::http::props::{PaginationProps, SearchFilters};

#[derive(Serialize, TS)]
pub struct RoleIndexProps {
    pub roles: Vec<RoleRow>,
    pub pagination: PaginationProps,
    pub filters: SearchFilters,
    pub can: RoleAbilities,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RoleRow {
    pub id: Uuid,
    pub name: String,
    pub is_protected: bool,
    pub permissions_count: u64,
    pub users_count: u64,
}

/// What the user may do on the roles page. Every role ability depends only on the user's
/// permissions, so the page gets them once rather than per row.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RoleAbilities {
    pub create: bool,
    pub update: bool,
    pub delete: bool,
    pub assign_permissions: bool,
}

impl From<&Role> for RoleRow {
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
