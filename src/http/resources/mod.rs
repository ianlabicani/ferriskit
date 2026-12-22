//! What the JSON API sends: one struct per record, each listing every field it exposes. See
//! `.ai/rules/api.md`.

pub mod mcp;
pub mod oauth;

use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::Value;

use crate::features::access_control::Permission;
use crate::features::accounts::{ApiLoginChallenge, ApiToken};
use crate::features::passkeys::Started;
use crate::http::props::PaginationProps;
use crate::models::User;

/// One page of a list.
#[derive(Serialize)]
pub struct PageResource<T> {
    pub data: Vec<T>,
    pub pagination: PaginationProps,
}

#[derive(Serialize)]
pub struct MessageResource {
    pub message: &'static str,
}

#[derive(Serialize)]
pub struct UserResource {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    pub permissions: Vec<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl UserResource {
    pub fn new(user: &User, permissions: &[Permission]) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            email_verified_at: user.email_verified_at,
            permissions: permissions.iter().map(|permission| permission.name.clone()).collect(),
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

#[derive(Serialize)]
pub struct ApiTokenResource {
    pub id: Uuid,
    pub name: String,
    pub created_at: Timestamp,
    pub last_used_at: Option<Timestamp>,
    pub expires_at: Timestamp,
}

impl From<&ApiToken> for ApiTokenResource {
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

/// What a page asks the browser's authenticator for, as WebAuthn's own JSON, and the id to answer with.
#[derive(Serialize)]
pub struct PasskeyCeremonyResource {
    pub ceremony: String,
    pub options: Value,
}

impl From<Started> for PasskeyCeremonyResource {
    fn from(started: Started) -> Self {
        Self {
            ceremony: started.id,
            options: started.options,
        }
    }
}

/// Where a password manager sends its user to add or manage passkeys
/// (`/.well-known/passkey-endpoints`).
#[derive(Serialize)]
pub struct PasskeyEndpointsResource {
    pub enroll: String,
    pub manage: String,
}

/// The answer to a login with the right password, when the account has two-factor on.
#[derive(Serialize)]
pub struct LoginChallengeResource {
    pub challenge_token: String,
    pub expires_at: Timestamp,
}

impl From<ApiLoginChallenge> for LoginChallengeResource {
    fn from(challenge: ApiLoginChallenge) -> Self {
        Self {
            challenge_token: challenge.token,
            expires_at: challenge.expires_at,
        }
    }
}

/// A token just issued: the only response that carries the bearer token itself.
#[derive(Serialize)]
pub struct IssuedTokenResource {
    pub token: String,
    #[serde(flatten)]
    pub details: ApiTokenResource,
}

impl IssuedTokenResource {
    pub fn new(token: &ApiToken) -> laravel::Result<Self> {
        Ok(Self {
            token: token.plain_text()?,
            details: ApiTokenResource::from(token),
        })
    }
}
