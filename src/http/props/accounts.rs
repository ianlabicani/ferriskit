use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;
use ts_rs::TS;

use super::PaginationProps;
use crate::features::accounts::ApiToken;

#[derive(Serialize, TS)]
pub struct VerifyEmailProps {
    pub email: String,
}

/// The reset token stays in the page's URL (`/reset-password/{token}`), where the page reads it: props
/// never carry a token.
#[derive(Serialize, TS)]
pub struct ResetPasswordProps {
    pub email: String,
}

/// The account itself is the shared `auth.user`; repeating its `name` here would overwrite the
/// shared app `name`.
#[derive(Serialize, TS)]
pub struct ProfileEditProps {
    pub can: ProfileAbilities,
}

#[derive(Serialize, TS)]
pub struct ProfileAbilities {
    pub delete: bool,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ApiTokenIndexProps {
    /// Where an AI client connects, with one of these tokens.
    pub mcp_url: String,
    pub tokens: Vec<ApiTokenRow>,
    pub pagination: PaginationProps,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ApiTokenRow {
    pub id: Uuid,
    pub name: String,
    #[ts(type = "string")]
    pub created_at: Timestamp,
    #[ts(type = "string | null")]
    pub last_used_at: Option<Timestamp>,
    #[ts(type = "string")]
    pub expires_at: Timestamp,
}

impl From<&ApiToken> for ApiTokenRow {
    fn from(token: &ApiToken) -> Self {
        Self {
            id: token.id,
            name: token.name.clone(),
            created_at: token.created_at,
            last_used_at: token.last_used_at,
            expires_at: token.expires_at,
        }
    }
}

/// Flashed once as `newApiToken` after a token is created, for its owner to copy.
#[derive(Serialize, TS)]
pub struct NewApiToken {
    pub id: Uuid,
    pub name: String,
    pub secret: String,
}
