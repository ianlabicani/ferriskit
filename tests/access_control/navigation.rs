use app::features::access_control::{Role, SystemPermission};
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::user_with;

fn abilities(view_roles: bool, view_permissions: bool, view_users: bool) -> serde_json::Value {
    json!({ "viewRoles": view_roles, "viewPermissions": view_permissions, "viewUsers": view_users })
}

#[laravel::test]
async fn guests_get_no_navigation_abilities(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .equals("auth.can", abilities(false, false, false));
}

#[laravel::test]
async fn each_permission_opens_its_settings_page(app: Application) -> laravel::Result<()> {
    for (permission, expected) in [
        (SystemPermission::ManageRoles, abilities(true, false, false)),
        (SystemPermission::AssignPermissions, abilities(true, false, false)),
        (SystemPermission::ManagePermissions, abilities(false, true, false)),
        (SystemPermission::AssignRoles, abilities(false, false, true)),
    ] {
        let user = user_with(&[permission]).await?;
        app.get("/dashboard")
            .acting_as(&user)
            .await
            .assert_inertia()
            .equals("auth.can", expected);
    }
    Ok(())
}

#[laravel::test]
async fn an_ability_goes_once_its_role_does(app: Application) -> laravel::Result<()> {
    let user = user_with(&[SystemPermission::AssignRoles]).await?;
    let roles: Vec<Role> = user.roles().get().await?;
    user.roles().detach(&roles).await?;

    app.get("/dashboard")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("auth.can", abilities(false, false, false));
    Ok(())
}

#[laravel::test]
async fn permission_names_never_reach_the_page(app: Application) -> laravel::Result<()> {
    let user = user_with(&SystemPermission::ALL).await?;

    let response = app.get("/dashboard").acting_as(&user).await;
    for permission in SystemPermission::ALL {
        response.assert_dont_see(permission.name());
    }
    Ok(())
}
