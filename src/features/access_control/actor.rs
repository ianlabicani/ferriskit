use laravel::auth::Authenticated;
use laravel::axum::extract::FromRequestParts;
use laravel::axum::http::request::Parts;

use super::models::{Permission, Role};
use super::system::SystemPermission;
use crate::models::User;

/// The user an Action or Query acts for. Handlers receive it as an extractor, which requires an
/// authenticated request; nothing else in a request builds one. See `.ai/rules/actions.md`.
#[derive(Debug, Clone)]
pub struct Actor(User);

impl Actor {
    /// Acts as `user` without a request: for console commands, seeders, jobs, and tests, which
    /// decide for themselves who acts. Never call it from `src/http/`; the write-path check refuses
    /// it there.
    pub fn trusted(user: User) -> Self {
        Self(user)
    }

    pub fn user(&self) -> &User {
        &self.0
    }

    /// Whether any of the actor's roles grants `permission`.
    pub async fn has_permission(&self, permission: SystemPermission) -> laravel::Result<bool> {
        self.0
            .roles()
            .query()
            .has_where(Role::permissions, Permission::name.eq(permission.name()))
            .exists()
            .await
    }

    /// The permissions the actor's roles grant.
    pub async fn permissions(&self) -> laravel::Result<Vec<Permission>> {
        let roles: Vec<u64> = self.0.roles().get().await?.iter().map(|role| role.id).collect();
        Permission::query()
            .has_where(Permission::roles, Role::id.is_in(roles))
            .get()
            .await
    }
}

impl<S: Send + Sync> FromRequestParts<S> for Actor {
    type Rejection = laravel::Error;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> laravel::Result<Self> {
        let Authenticated(user) = Authenticated::<User>::from_request_parts(parts, state).await?;
        Ok(Self(user))
    }
}
