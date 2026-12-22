//! Signing a browser in once its user proved who they are: with a code asked for first, when the
//! account has two-factor on. See `.ai/rules/features/two-factor.md`.

use laravel::auth::Auth;
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};

use crate::features::two_factor::{AuthenticatorQuery, ProvenPassword};
use crate::http::handlers::{dashboard, two_factor_challenges};
use crate::models::User;

const PENDING: &str = "two_factor.pending";
const PENDING_MINUTES: i64 = 5;

/// Someone who proved a password in this session and still owes the code.
#[derive(Serialize, Deserialize)]
pub struct PendingSignIn {
    pub proven: ProvenPassword,
    pub remember: bool,
    ends_at: Timestamp,
}

impl PendingSignIn {
    /// The one in this session, unless it took too long.
    pub fn of(session: &Session) -> Option<Self> {
        session
            .get::<Self>(PENDING)
            .filter(|pending| laravel::now().timestamp() < pending.ends_at)
    }

    /// Finishes it, for the user the right code let in.
    pub async fn finish(self, auth: &Auth<User>, session: &Session, user: &User) -> laravel::Result<Redirect> {
        session.forget(PENDING);
        auth.login(user).remember(self.remember).await?;
        Ok(Redirect::intended(dashboard::show, ()))
    }
}

/// Signs `user` in and sends them where they were going, or to the page that asks for a code. Every
/// way in that a password, or a link to reset one, opens ends here, never at `Auth::login`.
pub async fn sign_in(auth: &Auth<User>, session: &Session, user: &User, remember: bool) -> laravel::Result<Redirect> {
    let authenticator = AuthenticatorQuery.handle(user).await?;
    if authenticator.is_some_and(|authenticator| authenticator.is_on()) {
        let pending = PendingSignIn {
            proven: ProvenPassword::of(user)?,
            remember,
            ends_at: laravel::now().timestamp() + PENDING_MINUTES.minutes(),
        };
        // Someone may have planted the cookie this browser came with.
        session.regenerate()?;
        session.put(PENDING, pending);
        return Ok(redirect!(two_factor_challenges::create));
    }
    auth.login(user).remember(remember).await?;
    Ok(Redirect::intended(dashboard::show, ()))
}
