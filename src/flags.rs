//! The app's feature flags: merged work that is not ready for users, switched off. A flag names
//! itself twice, and starts off until `laravel flag <name> on`. See `.ai/rules/flags.md`.
//!
//! ```ignore
//! /// The one-page checkout.
//! #[flag(name = "new-checkout")]
//! pub async fn new_checkout(_user: Option<&User>) -> laravel::Result<bool> {
//!     is_released("new-checkout").await
//! }
//! ```

use std::collections::BTreeMap;

use laravel::feature::{self, OptionalFeatures, flag};
use serde_json::Value;

use crate::config::flags::Flags;
use crate::models::User;

/// The flags switched on for everyone. Laravel changes only the values it already stored, so this
/// is how a user who is checked later gets a flag that is on.
#[flag(name = "released")]
pub fn released_flags() -> Option<Vec<String>> {
    None
}

/// What a flag answers for someone who was never checked before.
pub async fn is_released(name: &str) -> laravel::Result<bool> {
    if laravel::config().section::<Flags>().all_on {
        return Ok(true);
    }
    let released = feature::value(released_flags).await?.unwrap_or_default();

    Ok(released.iter().any(|flag| flag == name))
}

/// Switches a flag for everyone: those already checked, and those checked from now on.
pub async fn switch_for_everyone(flag: feature::AnyFlag, on: bool) -> laravel::Result<()> {
    let name = flag.name().to_string();
    let mut names = feature::value(released_flags).await?.unwrap_or_default();
    names.retain(|other| *other != name);
    if on {
        names.push(name);
        feature::everyone().activate(flag).await?;
    } else {
        feature::everyone().deactivate(flag).await?;
    }

    feature::activate_with(released_flags, names).await
}

/// Whether each flag is on for a visitor, by name, for the shared `flags` prop.
pub async fn flags_for(user: &Option<User>) -> laravel::Result<BTreeMap<String, bool>> {
    let flags = user.features().all().await?;

    Ok(flags
        .into_iter()
        .map(|(name, value)| (name, !matches!(value, Value::Bool(false))))
        .collect())
}
