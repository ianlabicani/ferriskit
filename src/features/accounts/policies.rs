use laravel::auth::policy;

use crate::models::User;

/// A user's own account: identity checks, the one case `.ai/rules/policies.md` allows besides
/// permissions. Nobody manages another user's account here; AccessControl assigns their roles.
pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub async fn view(user: &User, account: &User) -> laravel::Result<bool> {
        Ok(user.id == account.id)
    }

    pub async fn update(user: &User, account: &User) -> laravel::Result<bool> {
        Ok(user.id == account.id)
    }

    pub async fn delete(user: &User, account: &User) -> laravel::Result<bool> {
        Ok(user.id == account.id && !account.is_protected)
    }
}
