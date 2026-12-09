use laravel::hash::Password;
use laravel::model::create;

use crate::models::User;

/// A new account, unverified and holding no role. Anyone may register (`.ai/rules/features/accounts.md`).
pub struct RegisterUserAction;

impl RegisterUserAction {
    pub async fn handle(&self, name: &str, email: &str, password: &Password) -> laravel::Result<User> {
        create!(User { name, email, password }).await
    }
}
