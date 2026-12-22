//! The email that tells an owner their account's security changed. See `.ai/rules/features/accounts.md`.

use laravel::mail::{self, Mailable, Message};
use laravel::prelude::*;
use laravel::view::{data, view};

use crate::http::handlers::password_resets;
use crate::models::User;

/// What changed about how an account is signed in to, or who may act for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SecurityChange {
    EmailChanged,
    PasswordChanged,
    PasswordReset,
    TwoFactorOn,
    TwoFactorOff,
    RecoveryCodesReplaced,
    RecoveryCodeUsed { left: usize },
    PasskeyAdded { name: String },
    PasskeyRemoved { name: String },
    ApiTokenCreated { name: String },
    AppConnected { name: String },
}

impl SecurityChange {
    fn subject(&self) -> &'static str {
        match self {
            Self::EmailChanged => "Your email address was changed",
            Self::PasswordChanged => "Your password was changed",
            Self::PasswordReset => "Your password was reset",
            Self::TwoFactorOn => "Two-factor authentication was turned on",
            Self::TwoFactorOff => "Two-factor authentication was turned off",
            Self::RecoveryCodesReplaced => "Your recovery codes were replaced",
            Self::RecoveryCodeUsed { .. } => "A recovery code was used to sign in",
            Self::PasskeyAdded { .. } => "A passkey was added",
            Self::PasskeyRemoved { .. } => "A passkey was removed",
            Self::ApiTokenCreated { .. } => "An API token was created",
            Self::AppConnected { .. } => "An app was connected",
        }
    }

    fn details(&self) -> String {
        match self {
            Self::EmailChanged => "Your account now uses another address, so this one no longer signs in.".into(),
            Self::PasswordChanged => "Your other browsers were signed out.".into(),
            Self::PasswordReset => {
                "Your other browsers were signed out, and your passkeys, API tokens, and connected apps were removed."
                    .into()
            }
            Self::TwoFactorOn => "Signing in now asks for a code. Your other browsers were signed out, and your \
                passkeys, API tokens, and connected apps were removed."
                .into(),
            Self::TwoFactorOff => "Signing in no longer asks for a code.".into(),
            Self::RecoveryCodesReplaced => "The old codes no longer work.".into(),
            Self::RecoveryCodeUsed { left } => format!("Recovery codes left: {left}."),
            Self::PasskeyAdded { name } => format!("\"{name}\" can now sign in to your account."),
            Self::PasskeyRemoved { name } => format!("\"{name}\" can no longer sign in to your account."),
            Self::ApiTokenCreated { name } => format!("\"{name}\" can now use the API as you."),
            Self::AppConnected { name } => format!("\"{name}\" can now act for you."),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SecurityAlert {
    pub change: SecurityChange,
}

impl Mailable for SecurityAlert {
    fn build(&self) -> laravel::Result<Message> {
        let subject = self.change.subject();
        // Two that a reset cannot undo, so the owner is told to write to us: the old address can no longer ask
        // for one, and one now also asks for a code that only the intruder has.
        let reset_url = match self.change {
            SecurityChange::EmailChanged | SecurityChange::TwoFactorOn => None,
            _ => Some(route!(password_resets::create)?),
        };
        Ok(Message::new().subject(subject).view(view(
            "mail.security-alert",
            data! { subject, details => self.change.details(), reset_url },
        )))
    }
}

/// Tells `owner` what changed, once the current transaction commits. An address nobody verified may be a
/// stranger's, so it is told nothing.
pub async fn tell(owner: &User, change: SecurityChange) -> laravel::Result<()> {
    if owner.email_verified_at.is_some() {
        mail::to(owner).queue(SecurityAlert { change }).await?;
    }
    Ok(())
}
