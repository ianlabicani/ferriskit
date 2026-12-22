//! The signed-in user's own profile.

use laravel::prelude::*;
use laravel::validation::{Validate, invalid};
use serde::Deserialize;
use serde_json::{Value, json};

use super::app_info::Nothing;
use super::{Effect, Member, Tool};
use crate::features::accounts::{UpdateProfileAction, UserPolicy};
use crate::http::resources::mcp::Profile;
use crate::models::User;

fn profile_fields() -> Value {
    json!({
        "id": { "type": "string", "format": "uuid" },
        "name": { "type": "string" },
        "email": { "type": "string" },
        "email_verified": { "type": "boolean" },
    })
}

pub struct ShowMyProfile;

impl Tool for ShowMyProfile {
    type Caller = Member;
    type Input = Nothing;
    type Output = Profile;

    const NAME: &'static str = "show_my_profile";
    const TITLE: &'static str = "Show my profile";
    const DESCRIPTION: &'static str =
        "Show the signed-in user's profile: name, email, and whether the email is verified.";
    const EFFECT: Effect = Effect::Reads;

    fn input() -> Value {
        json!({})
    }

    fn output() -> Value {
        profile_fields()
    }

    async fn authorize(caller: &Member) -> laravel::Result<()> {
        let user = caller.actor.user();
        user.authorize(UserPolicy::view, user).await
    }

    async fn handle(caller: &Member, _: Nothing) -> laravel::Result<Profile> {
        Ok(Profile::from(caller.actor.user()))
    }
}

#[derive(Deserialize, Validate)]
pub struct ProfileInput {
    #[serde(default)]
    #[validate(required, max_length(255))]
    name: String,
    #[serde(default)]
    #[validate(required, email, max_length(255))]
    email: String,
}

pub struct UpdateMyProfile;

impl Tool for UpdateMyProfile {
    type Caller = Member;
    type Input = ProfileInput;
    type Output = Profile;

    const NAME: &'static str = "update_my_profile";
    const TITLE: &'static str = "Update my profile";
    const DESCRIPTION: &'static str = "Change the signed-in user's name and email. A name change applies at once. Changing \
        the email asks for confirmation first, because these tools stop working until the user verifies the new address.";
    const EFFECT: Effect = Effect::Consequential;
    const REQUIRED: &'static [&'static str] = &["name", "email"];

    fn input() -> Value {
        json!({
            "name": { "type": "string", "description": "The user's full name." },
            "email": { "type": "string", "description": "The user's email address." },
        })
    }

    fn output() -> Value {
        profile_fields()
    }

    async fn authorize(caller: &Member) -> laravel::Result<()> {
        let user = caller.actor.user();
        user.authorize(UserPolicy::update, user).await
    }

    async fn summary(caller: &Member, input: &ProfileInput) -> laravel::Result<Option<String>> {
        let user = caller.actor.user();
        let email = input.email.to_lowercase();
        if email == user.email {
            return Ok(None);
        }
        let mut summary = format!(
            "Change your email from {} to {email}. It will be unverified until you open the link sent there.",
            user.email
        );
        if input.name != user.name {
            summary += &format!(" Also change your name from {} to {}.", user.name, input.name);
        }
        Ok(Some(summary))
    }

    async fn handle(caller: &Member, input: ProfileInput) -> laravel::Result<Profile> {
        let before = caller.actor.user();
        let email = input.email.to_lowercase();
        // The page's `unique(.., ignore = user)` rule needs a request.
        if User::query()
            .filter(User::email.eq(&email))
            .filter(User::id.ne(before.id))
            .exists()
            .await?
        {
            invalid!(email => "Another account already uses this email address; ask the user for a different one.");
        }
        let user = UpdateProfileAction.handle(&caller.actor, &input.name, &email).await?;
        if user.email != before.email {
            caller.verification.send_link(&user).await?;
        }
        Ok(Profile::from(&user))
    }
}
