use std::collections::BTreeMap;

use laravel::str::Uuid;
use serde::Serialize;
use ts_rs::TS;

use crate::models::User;

/// Props every page receives, from `HandleInertiaRequests::share`.
#[derive(Serialize, TS)]
pub struct SharedProps {
    pub name: String,
    pub status: Option<String>,
    pub auth: AuthProps,
    /// Whether each flag is on for the visitor, by name. A map, because flags come and go.
    pub flags: BTreeMap<String, bool>,
}

#[derive(Serialize, TS)]
pub struct AuthProps {
    pub user: Option<AuthUser>,
    pub can: NavigationAbilities,
}

/// Which settings pages the user may open, for the navigation. Never permission names.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NavigationAbilities {
    pub view_roles: bool,
    pub view_permissions: bool,
    pub view_users: bool,
}

/// The signed-in user, as every page sees them.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AuthUser {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub email_verified: bool,
}

impl From<&User> for AuthUser {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            email_verified: user.email_verified_at.is_some(),
        }
    }
}

/// A one-time notice after a write, flashed as `toast` and shown by the app layout.
#[derive(Serialize, TS)]
pub struct Toast {
    #[serde(rename = "type")]
    #[ts(rename = "type")]
    pub kind: ToastKind,
    pub message: String,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum ToastKind {
    Success,
    Info,
    Warning,
    Error,
}

impl Toast {
    pub fn success(message: impl Into<String>) -> Self {
        Self {
            kind: ToastKind::Success,
            message: message.into(),
        }
    }
}
