use app::features::access_control::{
    AccessControlError, BootstrapAccessControlAction, Permission, Role, SUPER_ADMIN, SystemPermission,
};
use app::models::User;
use laravel::config::app::Environment;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn bootstrap() -> laravel::Result<User> {
    BootstrapAccessControlAction
        .handle("Root", "root@example.com", "password")
        .await
}

#[laravel::test]
async fn it_creates_the_protected_system_records(app: Application) -> laravel::Result<()> {
    let user = bootstrap().await?;

    let role = Role::query().filter(Role::name.eq(SUPER_ADMIN)).first_or_fail().await?;
    let mut granted: Vec<String> = role.permissions().get().await?.into_iter().map(|p| p.name).collect();
    granted.sort();
    let mut system: Vec<&str> = SystemPermission::ALL.iter().map(|p| p.name()).collect();
    system.sort();

    assert!(role.is_protected && user.is_protected);
    assert_eq!(granted, system);
    assert!(
        Permission::query()
            .get()
            .await?
            .iter()
            .all(|permission| permission.is_protected)
    );
    assert_eq!(
        user.roles().get().await?.iter().map(|r| r.id).collect::<Vec<_>>(),
        [role.id]
    );
    app.assert_database_count("permissions", 4).await;
    Ok(())
}

#[laravel::test]
async fn running_it_again_changes_nothing(app: Application) -> laravel::Result<()> {
    let first = bootstrap().await?;
    let second = BootstrapAccessControlAction
        .handle("Other", "root@example.com", "other-password")
        .await?;

    assert_eq!((second.id, second.name.as_str()), (first.id, "Root"));
    app.assert_database_count("roles", 1).await;
    app.assert_database_count("permissions", 4).await;
    app.assert_database_count("role_user", 1).await;
    app.assert_database_count("permission_role", 4).await;
    Ok(())
}

#[laravel::test]
async fn an_unprotected_system_record_stops_it(app: Application) -> laravel::Result<()> {
    create!(Role { name: SUPER_ADMIN }).await?;

    let error = bootstrap().await.expect_err("the bootstrap should stop");

    assert_eq!(
        error.downcast_ref::<AccessControlError>(),
        Some(&AccessControlError::SystemRecordIsNotProtected(SUPER_ADMIN.to_string()))
    );
    app.assert_database_count("permissions", 0).await;
    Ok(())
}

#[laravel::test]
async fn the_seeder_bootstraps_once_from_config(app: Application) -> laravel::Result<()> {
    app.seed(app::seeders::access_control).await;
    app.seed(app::seeders::access_control).await;

    let admin = User::query()
        .filter(User::email.eq("admin@example.com"))
        .first_or_fail()
        .await?;
    assert!(admin.is_protected);
    app.assert_database_count("users", 1).await;
    Ok(())
}

#[test]
fn only_a_developers_machine_has_a_known_password() {
    let admin = app::config::access_control::SuperAdmin {
        name: "Root".into(),
        email: None,
        password: None,
    };

    for public in [
        Environment::Production,
        Environment::Staging,
        Environment::Other("preview".into()),
    ] {
        assert!(admin.credentials(&public).is_err(), "{public:?}");
    }
    assert_eq!(
        admin.credentials(&Environment::Local).unwrap(),
        ("admin@example.com", "password")
    );
}
