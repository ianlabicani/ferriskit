use serde::Serialize;
use ts_rs::TS;

use crate::models::User;

/// Props every page receives, from `HandleInertiaRequests::share`.
#[derive(Serialize, TS)]
pub struct SharedProps {
    pub name: String,
    pub status: Option<String>,
    pub auth: AuthProps,
}

#[derive(Serialize, TS)]
pub struct AuthProps {
    pub user: Option<AuthUser>,
}

/// The signed-in user, as every page sees them.
#[derive(Serialize, TS)]
pub struct AuthUser {
    pub id: u64,
    pub name: String,
    pub email: String,
}

impl From<&User> for AuthUser {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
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
