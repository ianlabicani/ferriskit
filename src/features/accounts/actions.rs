use laravel::OrAbort;
use laravel::auth::Passwords;
use laravel::auth::events::{EmailVerified, LoginFailed};
use laravel::hash::{self, Password};
use laravel::model::{create, update};
use laravel::str::Uuid;
use laravel::stream::TryStreamExt;
use laravel::time::{Timestamp, ToSpan};
use laravel::{cache, db, event};

use super::api_login::ApiLoginChallenge;
use super::models::ApiToken;
use crate::config::api_tokens::ApiTokens;
use crate::events::PasswordNoLongerEnough;
use crate::features::access_control::Actor;
use crate::features::two_factor::{AuthenticatorQuery, PassTwoFactorChallengeAction, TwoFactorAnswer};
use crate::mail::{SecurityChange, tell};
use crate::models::User;

/// A new account, unverified and holding no role. Anyone may register (`.ai/rules/features/accounts.md`).
pub struct RegisterUserAction;

impl RegisterUserAction {
    pub async fn handle(&self, name: &str, email: &str, password: &Password) -> laravel::Result<User> {
        create!(User { name, email, password }).await
    }
}

/// The actor's name and email. A new email is unverified until its link is opened.
pub struct UpdateProfileAction;

impl UpdateProfileAction {
    pub async fn handle(&self, actor: &Actor, name: &str, email: &str) -> laravel::Result<User> {
        let user = db::transaction(async |_| {
            // Read again, because an update writes only what differs from the copy it starts from, and
            // the old address may have been verified since the actor was loaded.
            let mut user = User::query().lock_for_update().find_or_fail(actor.user().id).await?;
            if user.email == email {
                update!(user { name }).await?;
            } else {
                let before = user.clone();
                update!(user {
                    name,
                    email,
                    email_verified_at: None::<Timestamp>
                })
                .await?;
                tell(&before, SecurityChange::EmailChanged).await?;
            }
            Ok::<_, laravel::Error>(user)
        })
        .await?;
        tracing::info!(user.id = %user.id, "Profile updated");
        Ok(user)
    }
}

/// Sets a new password with the token from a reset link, and ends everything the old one had let in,
/// or does neither. The link proves the address it was sent to; one already verified keeps its time.
pub struct ResetPasswordAction;

impl ResetPasswordAction {
    pub async fn handle(
        &self,
        passwords: &Passwords<User>,
        email: &str,
        token: &str,
        password: &Password,
    ) -> laravel::Result<User> {
        db::transaction(async |_| {
            let mut user = passwords.reset(email, token, password).await?;
            // The address may have changed while the token was checked; the link says nothing of the new one.
            if user.email_verified_at.is_none() && user.email.eq_ignore_ascii_case(email) {
                update!(user {
                    email_verified_at: laravel::now()
                })
                .await?;
                event::dispatch(EmailVerified { user: user.clone() }).await?;
            }
            event::dispatch(PasswordNoLongerEnough { user: user.clone() }).await?;
            tell(&user, SecurityChange::PasswordReset).await?;
            Ok(user)
        })
        .await
    }
}

/// Ends the user's unused reset link, which would otherwise outlive a password they just changed. The
/// framework has no call for this, so it names the framework's cache key; the test in
/// `tests/accounts/password_reset.rs` fails if an upgrade changes it.
pub struct EndResetLinkAction;

impl EndResetLinkAction {
    pub async fn handle(&self, actor: &Actor) -> laravel::Result<()> {
        cache::forget(&format!("password_reset:web:{}", actor.user().id)).await?;
        Ok(())
    }
}

/// Closes the actor's account. The `deleting` hook refuses a protected account and the last super
/// admin; its lock needs this transaction.
pub struct DeleteAccountAction;

impl DeleteAccountAction {
    pub async fn handle(&self, actor: &Actor) -> laravel::Result<()> {
        let user = actor.user().clone();
        db::transaction(async |_| user.delete().await).await
    }
}

/// The most tokens one user holds, so that ending them all stays quick.
const MOST_TOKENS: usize = 50;

/// Issues an API token to `owner`: the signed-in user, or one who just proved their password. A 401 when
/// that password has changed since. Beyond [`MOST_TOKENS`] it replaces the oldest. The handler shows
/// [`ApiToken::plain_text`] once.
pub struct CreateApiTokenAction;

impl CreateApiTokenAction {
    pub async fn handle(&self, owner: &User, name: &str) -> laravel::Result<ApiToken> {
        let lifetime = laravel::config().section::<ApiTokens>().lifetime_days;
        db::transaction(async |_| {
            owner.lock_unless_password_changed().await?.or_abort(401)?;
            let tokens = ApiToken::query()
                .filter(ApiToken::user_id.eq(owner.id))
                .latest(ApiToken::created_at)
                .order_by(ApiToken::id.desc())
                .get()
                .await?;
            for oldest in tokens.into_iter().skip(MOST_TOKENS - 1) {
                oldest.delete().await?;
            }
            create!(ApiToken {
                user_id: owner.id,
                name,
                expires_at: laravel::now() + lifetime.days(),
            })
            .await
        })
        .await
    }
}

/// What the right password earns.
pub enum ApiLogin {
    Issued(ApiToken),
    /// The account has two-factor on, so the client must send a code too.
    Challenged(ApiLoginChallenge),
}

/// Issues a token to whoever proves the account's password, or a challenge when the account has
/// two-factor on; `None` when the password is wrong. The
/// framework's `Auth::validate` does this only on routes with a session.
pub struct LoginApiUserAction;

impl LoginApiUserAction {
    pub async fn handle(
        &self,
        email: &str,
        password: &Password,
        device_name: &str,
    ) -> laravel::Result<Option<ApiLogin>> {
        let user = User::first_where(User::email.eq(email)).await?;
        let proven = match &user {
            Some(user) => hash::check(password, &user.password).await,
            None => {
                // As slow as a check, so the time taken does not reveal which emails have accounts.
                hash::make(password).await?;
                false
            }
        };
        match user {
            Some(user) if proven => {
                db::transaction(async |_| {
                    // Locked before asking, so two-factor is not turned on between the answer and the token.
                    if user.lock_unless_password_changed().await?.is_none() {
                        return Ok(None);
                    }
                    let authenticator = AuthenticatorQuery.handle(&user).await?;
                    Ok(Some(
                        if authenticator.is_some_and(|authenticator| authenticator.is_on()) {
                            ApiLogin::Challenged(ApiLoginChallenge::start(&user, device_name).await?)
                        } else {
                            ApiLogin::Issued(CreateApiTokenAction.handle(&user, device_name).await?)
                        },
                    ))
                })
                .await
            }
            user => {
                let login = email.to_string();
                event::dispatch(LoginFailed { user, login }).await?;
                Ok(None)
            }
        }
    }
}

/// Issues the token a challenged login asked for, for the right code. `None` when the challenge ended
/// or was already used.
pub struct CompleteApiLoginAction;

impl CompleteApiLoginAction {
    pub async fn handle(&self, challenge: &str, answer: &TwoFactorAnswer) -> laravel::Result<Option<ApiToken>> {
        let Some(asked) = ApiLoginChallenge::find(challenge).await? else {
            return Ok(None);
        };
        let Some(user) = PassTwoFactorChallengeAction.handle(&asked.proven, answer).await? else {
            return Ok(None);
        };
        // Of two right answers sent at once, only the one that ends the challenge goes on.
        if !ApiLoginChallenge::end(challenge).await? {
            return Ok(None);
        }
        Ok(Some(CreateApiTokenAction.handle(&user, &asked.device_name).await?))
    }
}

/// Registers an account and issues its first token, or does neither.
pub struct RegisterApiUserAction;

impl RegisterApiUserAction {
    pub async fn handle(
        &self,
        name: &str,
        email: &str,
        password: &Password,
        device_name: &str,
    ) -> laravel::Result<(User, ApiToken)> {
        db::transaction(async |_| {
            let user = RegisterUserAction.handle(name, email, password).await?;
            let token = CreateApiTokenAction.handle(&user, device_name).await?;
            Ok((user, token))
        })
        .await
    }
}

/// Revokes one of the actor's tokens. Another user's token is a 404, like a missing one.
pub struct RevokeApiTokenAction;

impl RevokeApiTokenAction {
    pub async fn handle(&self, actor: &Actor, id: Uuid) -> laravel::Result<()> {
        ApiToken::query()
            .filter(ApiToken::user_id.eq(actor.user().id))
            .find_or_fail(id)
            .await?
            .delete()
            .await
    }
}

/// Revokes every token of `owner`, so nothing stays connected after a password reset.
pub struct RevokeAllApiTokensAction;

impl RevokeAllApiTokensAction {
    pub async fn handle(&self, owner: &User) -> laravel::Result<()> {
        db::transaction(async |_| {
            let tokens = ApiToken::query().filter(ApiToken::user_id.eq(owner.id)).get().await?;
            for token in tokens {
                token.delete().await?;
            }
            Ok(())
        })
        .await
    }
}

/// Marks a token as used now, at most once a minute, so a busy client doesn't write on every request.
pub struct RecordApiTokenUseAction;

impl RecordApiTokenUseAction {
    pub async fn handle(&self, token: &mut ApiToken) -> laravel::Result<()> {
        let now = laravel::now();
        if token
            .last_used_at
            .is_none_or(|used| used < Timestamp::from(now.clone() - 1.minutes()))
        {
            update!(token { last_used_at: now }).await?;
        }
        Ok(())
    }
}

/// Clears away tokens that ran out, which already sign nobody in.
pub struct DeleteExpiredApiTokensAction;

impl DeleteExpiredApiTokensAction {
    pub async fn handle(&self) -> laravel::Result<()> {
        let mut pages = ApiToken::query()
            .filter(ApiToken::expires_at.lt(laravel::now()))
            .chunk_by_id(100);
        let mut deleted = 0;
        while let Some(tokens) = pages.try_next().await? {
            for token in tokens {
                token.delete().await?;
                deleted += 1;
            }
        }
        tracing::info!(deleted, "Expired API tokens cleared away");
        Ok(())
    }
}
