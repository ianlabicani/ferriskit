use laravel::OrAbort;
use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::model::{create, update};
use laravel::rate_limit::{self, Limit};
use laravel::str::{self, Uuid};
use laravel::{crypt, db, event};
use serde::{Deserialize, Serialize};

use super::errors::TwoFactorError;
use super::models::Authenticator;
use super::totp::Totp;
use crate::events::PasswordNoLongerEnough;
use crate::features::access_control::Actor;
use crate::mail::{SecurityChange, tell};
use crate::models::User;

const RECOVERY_CODES: usize = 8;

/// Six digits are few enough to guess, so an account's codes may be tried five times a minute, from
/// everywhere together.
const TRIES: Limit = Limit::per_minute(5);

/// Five a minute is still thousands a day, enough to guess a code within weeks. Recovery codes are too
/// long to guess, so neither limit counts them, and someone who knows the password cannot use up the
/// owner's way in. The routes limit how often one address tries.
const CODES: Limit = Limit::per_day(50);

/// Gives the actor a new secret to add to their authenticator app, in place of one they never
/// confirmed.
pub struct StartTwoFactorAction;

impl StartTwoFactorAction {
    pub async fn handle(&self, actor: &Actor) -> laravel::Result<Authenticator> {
        db::transaction(async |_| {
            // Two starts at once: the second waits here, then replaces the first one's secret.
            User::query().lock_for_update().find_or_fail(actor.user().id).await?;
            if let Some(existing) = locked(actor.user().id).await? {
                if existing.is_on() {
                    return Err(TwoFactorError::AlreadyOn.into());
                }
                existing.delete().await?;
            }
            create!(Authenticator {
                user_id: actor.user().id,
                secret: Totp::generate_secret(),
            })
            .await
        })
        .await
    }
}

/// Turns two-factor on, with the authenticator `setup` names, once the actor proves their app shows the right codes, and ends what the
/// password alone had let in: their other browsers, and all that `PasswordNoLongerEnough` ends. Returns
/// the recovery codes, for the handler to show once; a 401 when the password has changed since the actor
/// was loaded, or this would put the old one back.
pub struct ConfirmTwoFactorAction;

impl ConfirmTwoFactorAction {
    pub async fn handle(
        &self,
        actor: &Actor,
        auth: &Auth<User>,
        setup: Option<Uuid>,
        code: &str,
        password: &Password,
    ) -> laravel::Result<Vec<String>> {
        let user = actor.user().clone();
        let codes = db::transaction(async |_| {
            // Whoever is being given a token now waits here, or already has one to revoke.
            user.lock_unless_password_changed().await?.or_abort(401)?;
            let mut authenticator = locked(user.id).await?.ok_or(TwoFactorError::NotStarted)?;
            if authenticator.is_on() {
                return Err(TwoFactorError::AlreadyOn.into());
            }
            if setup != Some(authenticator.id) {
                return Err(TwoFactorError::NotStarted.into());
            }
            let step = authenticator.accepts(code).ok_or(TwoFactorError::CodeIsWrong)?;
            let codes = new_recovery_codes();
            update!(authenticator {
                confirmed_at: laravel::now(),
                last_step: step,
                recovery_codes: codes.clone(),
            })
            .await?;
            event::dispatch(PasswordNoLongerEnough { user: user.clone() }).await?;
            // Setting the same password again signs out every other browser (`authentication.md`, "Logging
            // out other devices").
            auth.update_password(password).await?;
            tell(&user, SecurityChange::TwoFactorOn).await?;
            Ok::<_, laravel::Error>(codes)
        })
        .await?;
        tracing::info!(user.id = %user.id, "Two-factor turned on");
        Ok(codes)
    }
}

/// Replaces the actor's recovery codes. Returns the new ones, for the handler to show once.
pub struct RegenerateRecoveryCodesAction;

impl RegenerateRecoveryCodesAction {
    pub async fn handle(&self, actor: &Actor) -> laravel::Result<Vec<String>> {
        let codes = db::transaction(async |_| {
            let mut authenticator = locked(actor.user().id)
                .await?
                .filter(Authenticator::is_on)
                .ok_or(TwoFactorError::NotOn)?;
            let codes = new_recovery_codes();
            update!(authenticator {
                recovery_codes: codes.clone()
            })
            .await?;
            tell(actor.user(), SecurityChange::RecoveryCodesReplaced).await?;
            Ok::<_, laravel::Error>(codes)
        })
        .await?;
        tracing::info!(user.id = %actor.user().id, "Recovery codes replaced");
        Ok(codes)
    }
}

/// Turns the actor's two-factor off, or drops a setup they never confirmed.
pub struct TurnOffTwoFactorAction;

impl TurnOffTwoFactorAction {
    pub async fn handle(&self, actor: &Actor) -> laravel::Result<()> {
        db::transaction(async |_| {
            if let Some(authenticator) = locked(actor.user().id).await? {
                let was_on = authenticator.is_on();
                authenticator.delete().await?;
                if was_on {
                    tell(actor.user(), SecurityChange::TwoFactorOff).await?;
                }
            }
            Ok::<_, laravel::Error>(())
        })
        .await?;
        tracing::info!(user.id = %actor.user().id, "Two-factor turned off");
        Ok(())
    }
}

/// What a user signing in offers as their second step.
pub enum TwoFactorAnswer {
    Code(String),
    RecoveryCode(String),
}

impl TwoFactorAnswer {
    /// The answer in a form with a field for each. The recovery code wins, since typing one is
    /// deliberate.
    pub fn from_fields(code: Option<String>, recovery_code: Option<String>) -> Self {
        match recovery_code {
            Some(recovery_code) => Self::RecoveryCode(recovery_code),
            None => Self::Code(code.unwrap_or_default()),
        }
    }
}

/// Someone who proved a password and still owes the second step. It lasts only as long as that
/// password, which it holds as the stored hash, encrypted.
#[derive(Serialize, Deserialize)]
pub struct ProvenPassword {
    user: Uuid,
    hash: String,
}

impl ProvenPassword {
    pub fn of(user: &User) -> laravel::Result<Self> {
        Ok(Self {
            user: user.id,
            hash: crypt::encrypt(user.password.as_str())?,
        })
    }

    fn is_still(&self, user: &User) -> bool {
        crypt::decrypt::<String>(&self.hash).is_ok_and(|hash| hash == user.password.as_str())
    }
}

/// Lets in the user whose password was just proven, for a right answer. Each code works once. `None`
/// when the password has changed since.
pub struct PassTwoFactorChallengeAction;

impl PassTwoFactorChallengeAction {
    pub async fn handle(&self, proven: &ProvenPassword, answer: &TwoFactorAnswer) -> laravel::Result<Option<User>> {
        let user = proven.user;
        // Before counting, or whoever knew the old password could still use up the owner's tries.
        if !User::find(user).await?.is_some_and(|user| proven.is_still(&user)) {
            return Ok(None);
        }
        let tries = tries_key(user);
        // Counted here, so no way in can forget to, and before the transaction, so a refusal doesn't
        // undo the count.
        if let TwoFactorAnswer::Code(_) = answer {
            rate_limit::attempt(&tries, TRIES).await??;
            // Never cleared: the owner signing in must not give a guesser fifty more.
            let allowed = rate_limit::attempt(&codes_key(user), CODES).await?;
            allowed.map_err(|_| TwoFactorError::TooManyCodes)?;
        }

        let owner = db::transaction(async |_| {
            let owner = User::query().lock_for_update().find(user).await?;
            let Some(owner) = owner.filter(|owner| proven.is_still(owner)) else {
                return Ok(None);
            };
            // Turned off since the password was checked: there is nothing left to ask.
            let Some(mut authenticator) = locked(user).await?.filter(Authenticator::is_on) else {
                return Ok(Some(owner));
            };
            match answer {
                TwoFactorAnswer::Code(code) => {
                    let step = authenticator.accepts(code).ok_or(TwoFactorError::CodeIsWrong)?;
                    update!(authenticator { last_step: step }).await?;
                }
                TwoFactorAnswer::RecoveryCode(code) => {
                    let codes = authenticator.recovery_codes.as_deref().cloned().unwrap_or_default();
                    let left: Vec<String> = codes.iter().filter(|known| *known != code).cloned().collect();
                    if left.len() == codes.len() {
                        return Err(TwoFactorError::RecoveryCodeIsWrong.into());
                    }
                    let used = SecurityChange::RecoveryCodeUsed { left: left.len() };
                    update!(authenticator { recovery_codes: left }).await?;
                    tell(&owner, used).await?;
                    tracing::info!(user.id = %user, "Recovery code used");
                }
            }
            Ok::<_, laravel::Error>(Some(owner))
        })
        .await?;
        if owner.is_some() {
            rate_limit::clear(&tries).await?;
        }
        Ok(owner)
    }
}

/// Gives the owner back the tries that someone who knew their old password may have used up.
pub struct RestoreCodeTriesAction;

impl RestoreCodeTriesAction {
    pub async fn handle(&self, owner: &User) -> laravel::Result<()> {
        rate_limit::clear(&tries_key(owner.id)).await?;
        rate_limit::clear(&codes_key(owner.id)).await?;
        Ok(())
    }
}

fn tries_key(user: Uuid) -> String {
    format!("two-factor:{user}")
}

fn codes_key(user: Uuid) -> String {
    format!("two-factor-codes:{user}")
}

/// The user's authenticator, locked so that one code sent twice at once is accepted once.
async fn locked(user: Uuid) -> laravel::Result<Option<Authenticator>> {
    Authenticator::query()
        .filter(Authenticator::user_id.eq(user))
        .lock_for_update()
        .first()
        .await
}

fn new_recovery_codes() -> Vec<String> {
    (0..RECOVERY_CODES)
        .map(|_| format!("{}-{}", str::random(10), str::random(10)))
        .collect()
}
