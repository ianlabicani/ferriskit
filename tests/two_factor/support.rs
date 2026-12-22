use app::features::two_factor::{Authenticator, Totp};
use app::models::User;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;

/// A user whose two-factor is on, with the factory's secret and recovery codes.
pub async fn protected_user() -> laravel::Result<(User, Authenticator)> {
    let authenticator = Authenticator::factory().create().await?;
    let user = User::find_or_fail(authenticator.user_id).await?;
    Ok((user, authenticator))
}

/// What the user's app shows now.
pub fn code_now(authenticator: &Authenticator) -> String {
    code_in(authenticator, 0)
}

/// What the app shows `seconds` from now.
pub fn code_in(authenticator: &Authenticator, seconds: i64) -> String {
    Totp::new(&authenticator.secret).code_at(laravel::now().timestamp().as_second() + seconds)
}

/// Six digits the app shows neither now nor one step away.
pub fn wrong_code(authenticator: &Authenticator) -> String {
    let near = [-30, 0, 30].map(|seconds| code_in(authenticator, seconds));
    (0..4)
        .map(|digit| format!("{digit}").repeat(6))
        .find(|code| !near.contains(code))
        .unwrap()
}

pub async fn log_in(app: &Application, user: &User) -> TestResponse {
    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "password")])
        .await
}

/// Signs in and types the password again, as the two-factor page asks.
pub async fn confirmed(app: &Application, user: &User) -> TestResponse {
    app.post("/confirm-password")
        .acting_as(user)
        .form([("password", "password")])
        .await
}

/// Starts setting two-factor up in the browser `confirmed` answered, and returns what the page then shows.
pub async fn started(app: &Application, user: &User) -> laravel::Result<(TestResponse, Authenticator)> {
    let session = confirmed(app, user).await;
    let started = app
        .post("/settings/two-factor")
        .from("/settings/two-factor")
        .acting_as(user)
        .with_cookies_from(&session)
        .await;
    let waiting = authenticator_of(user).await?.unwrap();
    Ok((started, waiting))
}

pub async fn authenticator_of(user: &User) -> laravel::Result<Option<Authenticator>> {
    Authenticator::query()
        .filter(Authenticator::user_id.eq(user.id))
        .first()
        .await
}
