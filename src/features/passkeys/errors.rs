use laravel::errors::Status;

use crate::errors::DomainError;

/// One variant per Passkeys rule. See `.ai/rules/features/passkeys.md`.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error, Status)]
pub enum PasskeyError {
    #[error("That took too long. Please try again.")]
    #[status(422)]
    CeremonyEnded,

    #[error("Your passkey could not be verified. Please try again.")]
    #[status(422)]
    NotVerified,

    #[error("This passkey is not registered here.")]
    #[status(422)]
    NotRegistered,

    #[error("This passkey is already registered.")]
    #[status(422)]
    AlreadyRegistered,

    #[error("You already have 20 passkeys. Remove one to add another.")]
    #[status(422)]
    TooMany,
}

impl DomainError for PasskeyError {
    fn field(&self) -> &'static str {
        "passkey"
    }
}
