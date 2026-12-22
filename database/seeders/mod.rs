use laravel::config::app::Environment;
use laravel::db::seeder;
use laravel::model::create;

use crate::config::access_control::SuperAdmin;
use crate::features::access_control::BootstrapAccessControlAction;
use crate::models::User;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    access_control().await?;

    // User::factory().count(10).create().await?;

    // Its password is known, so it exists only where nobody else can sign in.
    if matches!(laravel::config().app.env, Environment::Local | Environment::Testing) {
        create!(User::factory() {
            name: "Test User",
            email: "test@example.com",
        })
        .await?;
    }

    Ok(())
}

/// The protected system permissions, the super-admin role, and its first user. Safe to run again.
#[seeder]
pub async fn access_control() -> laravel::Result<()> {
    let config = laravel::config();
    let admin = config.section::<SuperAdmin>();
    let (email, password) = admin.credentials(&config.app.env)?;
    BootstrapAccessControlAction
        .handle(&admin.name, email, password)
        .await?;
    Ok(())
}
