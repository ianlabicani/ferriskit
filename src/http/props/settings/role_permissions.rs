use laravel::str::Uuid;
use serde::Serialize;
use ts_rs::TS;

use crate::features::access_control::{Permission, Role};

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RolePermissionsEditProps {
    pub role: RoleSummary,
    pub permission_ids: Vec<Uuid>,
    pub permissions: Vec<AssignablePermission>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RoleSummary {
    pub id: Uuid,
    pub name: String,
    pub is_protected: bool,
}

/// A permission the role could grant. A protected role always keeps the protected ones, so the
/// page shows those checked and disabled.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AssignablePermission {
    pub id: Uuid,
    pub name: String,
    pub is_protected: bool,
}

impl From<&Role> for RoleSummary {
    fn from(role: &Role) -> Self {
        Self {
            id: role.id,
            name: role.name.clone(),
            is_protected: role.is_protected,
        }
    }
}

impl From<&Permission> for AssignablePermission {
    fn from(permission: &Permission) -> Self {
        Self {
            id: permission.id,
            name: permission.name.clone(),
            is_protected: permission.is_protected,
        }
    }
}
