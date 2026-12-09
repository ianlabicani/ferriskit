//! Shared setup for AccessControl's tests.

use app::features::access_control::{BootstrapAccessControlAction, Permission, Role, SystemPermission};
use app::models::User;

/// The protected root user, after bootstrapping the system records. Safe to call twice.
pub async fn root() -> laravel::Result<User> {
    BootstrapAccessControlAction
        .handle("Root", "root@example.com", "password")
        .await
}

/// A user whose one role grants exactly `permissions`.
pub async fn user_with(permissions: &[SystemPermission]) -> laravel::Result<User> {
    root().await?;
    let names: Vec<&str> = permissions.iter().map(|permission| permission.name()).collect();
    let granted = Permission::query().filter(Permission::name.is_in(names)).get().await?;
    let role = Role::factory().create().await?;
    role.permissions().attach(&granted).await?;
    let user = User::factory().create().await?;
    user.roles().attach([&role]).await?;
    Ok(user)
}
