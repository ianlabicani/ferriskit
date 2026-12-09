use app::features::access_control::{Permission, Role};
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn factories_create_unprotected_records(app: Application) -> laravel::Result<()> {
    let role = Role::factory().create().await?;
    let permission = Permission::factory().create().await?;

    assert!(!role.is_protected);
    assert!(!permission.is_protected);
    assert!(!User::factory().create().await?.is_protected);
    app.assert_database_count("roles", 1).await;
    Ok(())
}

#[laravel::test]
async fn users_are_found_through_their_roles(_app: Application) -> laravel::Result<()> {
    let editor = Role::factory().create().await?;
    let holder = User::factory().create().await?;
    User::factory().create().await?;
    holder.roles().attach([&editor]).await?;

    let holders = User::query()
        .has_where(User::roles, Role::id.eq(editor.id))
        .get()
        .await?;

    assert_eq!(holders.iter().map(|user| user.id).collect::<Vec<_>>(), [holder.id]);
    Ok(())
}
