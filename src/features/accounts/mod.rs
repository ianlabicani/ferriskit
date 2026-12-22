//! A user's own account: signing up, their profile, and closing it. See
//! `.ai/rules/features/accounts.md`.

mod actions;
mod policies;

pub use actions::{DeleteAccountAction, RegisterUserAction, UpdateProfileAction, VerifyResetEmailAction};
pub use policies::UserPolicy;
