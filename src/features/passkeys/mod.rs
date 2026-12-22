//! Signing in with a device instead of a password (WebAuthn). See `.ai/rules/features/passkeys.md`.

mod actions;
mod ceremony;
mod errors;
mod models;
mod queries;

pub use actions::{
    DeleteAllPasskeysAction, DeletePasskeyAction, PasskeyPurpose, RegisterPasskeyAction,
    StartPasskeyRegistrationAction, StartPasskeySignInAction, VerifyPasskeyAction,
};
pub use ceremony::Started;
pub use errors::PasskeyError;
pub use models::{Passkey, PasskeyFactory};
pub use queries::{PasskeyExistsQuery, PasskeyListQuery};
