use app::features::connected_apps::{AppClient, AppGrant};
use app::models::User;
use laravel::model::create;
use laravel::testing::prelude::*;

use crate::support::{connect, use_mcp};

const PAGE: &str = "/settings/ai-assistants";

#[laravel::test]
async fn guests_are_sent_to_login(app: Application) {
    app.get(PAGE).await.assert_redirect_to("/login");
}

#[laravel::test]
async fn the_page_lists_each_of_the_users_working_apps_once(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let client = create!(AppClient::factory() { name: "Claude" }).await?;
    for _ in 0..2 {
        create!(AppGrant::factory() { user_id: user.id, app_client_id: client.id }).await?;
    }
    create!(AppGrant::factory() { user_id: user.id, refresh_id: None }).await?;
    create!(AppGrant::factory().expired() { user_id: user.id }).await?;
    AppGrant::factory().create().await?;

    let page = app.get(PAGE).acting_as(&user).await.assert_inertia();

    page.component("Settings/AiAssistants");
    insta::assert_json_snapshot!(page.page().props, {
        ".auth.user.id" => "[id]",
        ".auth.user.name" => "[name]",
        ".auth.user.email" => "[email]",
        ".flags" => "[flags]",
        ".connectedApps[].id" => "[id]",
        ".connectedApps[].approvedAt" => "[time]",
    });
    Ok(())
}

#[laravel::test]
async fn a_user_disconnects_only_their_own_app(app: Application) -> laravel::Result<()> {
    let client = AppClient::factory().create().await?;
    let (user, other) = (User::factory().create().await?, User::factory().create().await?);
    let (access, _) = connect(&app, &user, &client).await;
    let (others, _) = connect(&app, &other, &client).await;
    let url = format!("/settings/connected-apps/{}", client.id);

    app.delete(&url)
        .acting_as(&user)
        .from(PAGE)
        .await
        .assert_redirect_to(PAGE);

    use_mcp(&app, &access).await.assert_unauthorized();
    use_mcp(&app, &others).await.assert_ok();
    app.delete(&url).acting_as(&user).await.assert_not_found();
    Ok(())
}
