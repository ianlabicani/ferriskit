use laravel::cache;
use laravel::str;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::features::two_factor::ProvenPassword;
use crate::models::User;

const MINUTES: i64 = 5;

/// An API login whose password was right and whose code is still owed. It lives in the cache, which
/// every server must share (`database` or `redis`, not `memory`, on more than one).
pub struct ApiLoginChallenge {
    pub token: String,
    pub expires_at: Timestamp,
}

#[derive(Serialize, Deserialize)]
pub(super) struct Asked {
    pub proven: ProvenPassword,
    pub device_name: String,
}

impl ApiLoginChallenge {
    pub(super) async fn start(user: &User, device_name: &str) -> laravel::Result<Self> {
        let token = str::random(40);
        let asked = Asked {
            proven: ProvenPassword::of(user)?,
            device_name: device_name.to_string(),
        };
        cache::put(&key(&token), &asked, MINUTES.minutes()).await?;
        Ok(Self {
            token,
            expires_at: laravel::now().timestamp() + MINUTES.minutes(),
        })
    }

    pub(super) async fn find(token: &str) -> laravel::Result<Option<Asked>> {
        cache::get(&key(token)).await
    }

    /// Whether this call ended it; `false` when it had ended.
    pub(super) async fn end(token: &str) -> laravel::Result<bool> {
        cache::forget(&key(token)).await
    }
}

fn key(token: &str) -> String {
    format!("api-login:{token}")
}
