use laravel::auth::events::EmailVerified;
use laravel::hash::Password;
use laravel::model::{create, update};
use laravel::time::Timestamp;
use laravel::{db, event};

use crate::features::access_control::Actor;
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
        let mut user = actor.user().clone();
        if user.email == email {
            update!(user { name }).await?;
        } else {
            update!(user {
                name,
                email,
                email_verified_at: None::<Timestamp>
            })
            .await?;
        }
        Ok(user)
    }
}

/// Verifies the address a password reset link was sent to: only its owner could open the link. An
/// address already verified keeps its original time.
pub struct VerifyResetEmailAction;

impl VerifyResetEmailAction {
    pub async fn handle(&self, mut user: User) -> laravel::Result<User> {
        if user.email_verified_at.is_none() {
            update!(user {
                email_verified_at: laravel::now()
            })
            .await?;
            event::dispatch(EmailVerified { user: user.clone() }).await?;
        }
        Ok(user)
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
