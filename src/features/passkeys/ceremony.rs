use laravel::cache;
use laravel::str;
use laravel::time::ToSpan;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use webauthn_rs::prelude::{Url, Webauthn, WebauthnBuilder};

use super::errors::PasskeyError;
use crate::config::domains::app_url;

const MINUTES: i64 = 5;

/// A ceremony that has begun: what to ask the browser's authenticator, and the id the answer must
/// come back with.
pub struct Started {
    pub id: String,
    pub options: Value,
}

/// This site, as authenticators know it: the app's host. A passkey works on the host it was made on
/// and nowhere else, so changing `APP_URL` or `APP_DOMAIN` ends every passkey.
pub(super) fn relying_party() -> laravel::Result<Webauthn> {
    let config = laravel::config();
    let origin = Url::parse(&app_url(&config, ""))?;
    let host = origin.host_str().unwrap_or_default();
    Ok(WebauthnBuilder::new(host, &origin)?.rp_name(&config.app.name).build()?)
}

/// Keeps what an answer is checked against. On the server, in the cache that every server must share,
/// because a copy the browser held could be sent twice.
pub(super) async fn begin(kind: &str, state: &impl Serialize) -> laravel::Result<String> {
    let id = str::random(40);
    cache::put(&key(kind, &id), state, MINUTES.minutes()).await?;
    Ok(id)
}

/// Takes it out, so one ceremony has one answer, right or wrong.
pub(super) async fn end<T: DeserializeOwned>(kind: &str, id: &str) -> laravel::Result<T> {
    let key = key(kind, id);
    let state = cache::get(&key).await?;
    // Of two answers sent at once, only the one that forgets it goes on.
    if !cache::forget(&key).await? {
        return Err(PasskeyError::CeremonyEnded.into());
    }
    state.ok_or_else(|| PasskeyError::CeremonyEnded.into())
}

fn key(kind: &str, id: &str) -> String {
    format!("passkey:{kind}:{id}")
}
