use app::features::passkeys::Passkey;
use app::models::User;
use laravel::cache;
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use laravel::time::ToSpan;
use serde::Deserialize;
use serde_json::Value;

/// What Chrome answered on `http://localhost:8000`, made by `tests/browser/record-passkeys.mjs`.
#[derive(Deserialize)]
pub struct Recording {
    user: Uuid,
    registration: Ceremony,
    pub first: Ceremony,
    pub second: Ceremony,
    /// Answered without checking the owner's fingerprint, face, or PIN.
    pub unverified: Ceremony,
}

#[derive(Deserialize)]
pub struct Ceremony {
    state: Value,
    pub answer: Value,
}

pub fn recording() -> Recording {
    serde_json::from_str(include_str!("recording.json")).unwrap()
}

/// The user the recorded device made its passkey for.
pub async fn owner() -> laravel::Result<User> {
    create!(User::factory() { id: recording().user }).await
}

/// Puts a recorded sign-in back where the server keeps one that has begun.
pub async fn begin_sign_in(id: &str, ceremony: &Ceremony) -> laravel::Result<()> {
    cache::put(&format!("passkey:sign-in:{id}"), &ceremony.state, 5.minutes()).await
}

/// Puts it back as one `user` began to confirm who is there.
pub async fn begin_confirmation(id: &str, user: &User, ceremony: &Ceremony) -> laravel::Result<()> {
    let key = format!("passkey:confirm:{}:{id}", user.id);
    cache::put(&key, &ceremony.state, 5.minutes()).await
}

pub async fn begin_registration(id: &str, user: &User) -> laravel::Result<()> {
    let key = format!("passkey:registration:{}", user.id);
    cache::put(&format!("{key}:{id}"), &recording().registration.state, 5.minutes()).await
}

pub fn registration_form(id: &str) -> [(&'static str, String); 3] {
    let [ceremony, credential] = form(id, &recording().registration);
    [("name", "My laptop".to_string()), ceremony, credential]
}

pub fn form(id: &str, ceremony: &Ceremony) -> [(&'static str, String); 2] {
    [
        ("ceremony", id.to_string()),
        ("credential", ceremony.answer.to_string()),
    ]
}

/// The recorded passkey, added through the site by its owner.
pub async fn registered(app: &Application) -> laravel::Result<(User, Passkey)> {
    let user = owner().await?;
    begin_registration("new", &user).await?;
    let session = confirmed(app, &user).await;
    app.post("/settings/passkeys")
        .from("/settings/passkeys")
        .acting_as(&user)
        .with_cookies_from(&session)
        .form(registration_form("new"))
        .await
        .assert_redirect_back_without_errors();
    let passkey = Passkey::query().first_or_fail().await?;
    Ok((user, passkey))
}

pub async fn sign_in(app: &Application, id: &str, ceremony: &Ceremony) -> laravel::Result<TestResponse> {
    begin_sign_in(id, ceremony).await?;
    Ok(send(app, id, ceremony).await)
}

pub async fn send(app: &Application, id: &str, ceremony: &Ceremony) -> TestResponse {
    app.post("/passkeys/login")
        .from("/login")
        .form(form(id, ceremony))
        .await
}

pub async fn confirmed(app: &Application, user: &User) -> TestResponse {
    app.post("/confirm-password")
        .acting_as(user)
        .form([("password", "password")])
        .await
}
