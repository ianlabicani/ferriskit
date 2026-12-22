//! One module per feature: `models.rs`, `actions.rs`, `queries.rs`, and `errors.rs`, with `mod.rs`
//! as the feature's public surface. See `docs/spec.md` section 4.2.

pub mod access_control;
pub mod accounts;
pub mod connected_apps;
pub mod mailbox;
pub mod passkeys;
pub mod two_factor;
