//! The signed-in user's own profile.

use laravel::prelude::*;
use laravel::validation::Validate;
use serde::Deserialize;
use serde_json::{Value, json};

use super::app_info::Nothing;
use super::{Effect, Member, Tool};
use crate::features::accounts::{UpdateProfileAction, UserPolicy};
use crate::http::resources::mcp::Profile;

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
}

/// The name only. Whoever changes the email can reset the password and own the account, and a
/// client answers its own confirmation, so that takes the person, on the profile page.
pub struct UpdateMyProfile;

impl Tool for UpdateMyProfile {
    type Caller = Member;
    type Input = ProfileInput;
    type Output = Profile;

    const NAME: &'static str = "update_my_profile";
    const TITLE: &'static str = "Update my profile";
    const DESCRIPTION: &'static str = "Change the signed-in user's name. Only the user can change their email, on the app's \
        profile page.";
    const EFFECT: Effect = Effect::Writes;
    const REQUIRED: &'static [&'static str] = &["name"];

    fn input() -> Value {
        json!({
            "name": { "type": "string", "description": "The user's full name." },
        })
    }

    fn output() -> Value {
        profile_fields()
    }

    async fn authorize(caller: &Member) -> laravel::Result<()> {
        let user = caller.actor.user();
        user.authorize(UserPolicy::update, user).await
    }

    async fn handle(caller: &Member, input: ProfileInput) -> laravel::Result<Profile> {
        let email = &caller.actor.user().email;
        let user = UpdateProfileAction.handle(&caller.actor, &input.name, email).await?;
        Ok(Profile::from(&user))
    }
}
