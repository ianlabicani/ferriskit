use laravel::str::Uuid;
use serde::Serialize;
use ts_rs::TS;

use crate::features::access_control::Permission;
use crate::http::props::{PaginationProps, SearchFilters};

#[derive(Serialize, TS)]
pub struct PermissionIndexProps {
    pub permissions: Vec<PermissionRow>,
    pub pagination: PaginationProps,
    pub filters: SearchFilters,
    pub can: PermissionAbilities,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PermissionRow {
    pub id: Uuid,
    pub name: String,
    pub is_protected: bool,
    pub roles_count: u64,
}

/// What the user may do on the permissions page, once for the page.
#[derive(Serialize, TS)]
pub struct PermissionAbilities {
    pub create: bool,
    pub update: bool,
    pub delete: bool,
}

impl From<&Permission> for PermissionRow {
    fn from(permission: &Permission) -> Self {
        Self {
            id: permission.id,
            name: permission.name.clone(),
            is_protected: permission.is_protected,
            roles_count: permission.roles.count(),
        }
    }
}
