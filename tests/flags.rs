//! The flag machinery, on a flag defined here. See `.ai/rules/flags.md`.

use app::flags::{flags_for, is_released};
use app::models::User;
use laravel::feature::flag;
use laravel::testing::prelude::*;

/// The default state, whatever CI's `Flags on` job sets.
fn flags_off() -> Application {
    app::testing::configure()
        .with_envs([("FLAGS_ALL_ON", "false")])
        .create()
}

fn flags_on() -> Application {
    app::testing::configure().with_envs([("FLAGS_ALL_ON", "true")]).create()
}

#[flag(name = "test-flag")]
pub async fn test_flag(_user: Option<&User>) -> laravel::Result<bool> {
    is_released("test-flag").await
}

/// Checked in a new scope, as each request has: a scope remembers what it already checked.
async fn is_on(app: &Application, user: &User) -> laravel::Result<bool> {
    app.scope(async || user.features().active(test_flag).await).await
}

#[laravel::test(app = flags_off)]
async fn a_flag_starts_off_for_users_and_guests(_app: Application) -> laravel::Result<()> {
    let user = Some(User::factory().create().await?);

    assert_eq!(flags_for(&user).await?.get("test-flag"), Some(&false));
    assert_eq!(flags_for(&None).await?.get("test-flag"), Some(&false));

    Ok(())
}

#[laravel::test(app = flags_off)]
async fn switching_it_on_reaches_those_already_checked_and_those_who_come_later(
    app: Application,
) -> laravel::Result<()> {
    let checked = User::factory().create().await?;
    is_on(&app, &checked).await?;

    app.command("flag test-flag on").await.assert_successful();
    let later = User::factory().create().await?;

    assert!(is_on(&app, &checked).await?);
    assert!(is_on(&app, &later).await?);

    app.command("flag test-flag off").await.assert_successful();
    let last = User::factory().create().await?;

    assert!(!is_on(&app, &checked).await?);
    assert!(!is_on(&app, &last).await?);

    Ok(())
}

#[laravel::test(app = flags_off)]
async fn switching_it_on_for_one_user_leaves_the_rest(app: Application) -> laravel::Result<()> {
    let [chosen, other] = [User::factory().create().await?, User::factory().create().await?];

    app.command(&format!("flag test-flag on --user={}", chosen.id))
        .await
        .assert_successful();

    assert!(chosen.features().active(test_flag).await?);
    assert!(!other.features().active(test_flag).await?);

    Ok(())
}

#[laravel::test(app = flags_off)]
async fn an_unknown_flag_or_user_changes_nothing(app: Application) -> laravel::Result<()> {
    app.command("flag nope on")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("There is no flag \"nope\". The flags in src/flags.rs: test-flag.");
    app.command("flag released on").await.assert_exit_code(1);
    app.command("flag test-flag on --user=0193e1a0-0000-7000-8000-000000000000")
        .await
        .assert_exit_code(1);

    Ok(())
}

#[laravel::test(app = flags_off)]
async fn pages_receive_whether_each_flag_is_on(app: Application) -> laravel::Result<()> {
    app.command("flag test-flag on").await.assert_successful();

    let page = app.get("/login").await.assert_inertia();

    assert_eq!(page.page().props["flags"]["test-flag"], true);

    Ok(())
}

#[laravel::test(app = flags_on)]
async fn every_flag_starts_on_when_the_whole_suite_runs_that_way(_app: Application) -> laravel::Result<()> {
    assert_eq!(flags_for(&None).await?.get("test-flag"), Some(&true));

    Ok(())
}
