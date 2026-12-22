use laravel::errors::Status;

use crate::errors::DomainError;

/// One variant per TwoFactor rule. See `.ai/rules/features/two-factor.md`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Status)]
pub enum TwoFactorError {
    #[error("Two-factor authentication is already on.")]
    #[status(422)]
    AlreadyOn,

    #[error("Two-factor authentication is not on.")]
    #[status(422)]
    NotOn,

    #[error("Start the setup again.")]
    #[status(422)]
    NotStarted,

    #[error("That code is wrong or was already used.")]
    #[status(422)]
    CodeIsWrong,

    #[error("That recovery code is wrong or was already used.")]
    #[status(422)]
    RecoveryCodeIsWrong,

    #[error("Too many codes were tried today. Use a recovery code, or try again later.")]
    #[status(422)]
    TooManyCodes,
}

impl DomainError for TwoFactorError {
    fn field(&self) -> &'static str {
        match self {
            Self::AlreadyOn | Self::NotOn => "two_factor",
            Self::NotStarted | Self::CodeIsWrong | Self::TooManyCodes => "code",
            Self::RecoveryCodeIsWrong => "recovery_code",
        }
    }
}
