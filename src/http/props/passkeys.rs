use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;
use ts_rs::TS;

use crate::features::passkeys::Passkey;

/// Whether to offer a passkey in place of the password.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmPasswordProps {
    pub has_passkeys: bool,
}

#[derive(Serialize, TS)]
pub struct PasskeysEditProps {
    pub passkeys: Vec<PasskeyRow>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PasskeyRow {
    pub id: Uuid,
    pub name: String,
    #[ts(type = "string")]
    pub created_at: Timestamp,
    #[ts(type = "string | null")]
    pub last_used_at: Option<Timestamp>,
}

impl From<&Passkey> for PasskeyRow {
    fn from(passkey: &Passkey) -> Self {
        Self {
            id: passkey.id,
            name: passkey.name.clone(),
            created_at: passkey.created_at,
            last_used_at: passkey.last_used_at,
        }
    }
}
