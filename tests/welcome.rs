use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn the_welcome_page_receives_typed_and_shared_props(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .component("Welcome")
        .equals("laravelVersion", laravel::VERSION)
        .equals("name", app.config().app.name.clone())
        .equals("status", serde_json::Value::Null);
}
