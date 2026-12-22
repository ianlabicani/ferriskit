//! The signed-in user's passkeys: listing, adding, and removing them.

use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::access_control::Actor;
use crate::features::accounts::UserPolicy;
use crate::features::passkeys::{
    DeletePasskeyAction, PasskeyListQuery, RegisterPasskeyAction, StartPasskeyRegistrationAction,
};
use crate::http::passkey_session;
use crate::http::props::{PasskeyRow, PasskeysEditProps, Toast};
use crate::http::resources::PasskeyCeremonyResource;

#[laravel::input]
#[validate(authenticated)]
pub struct StorePasskey {
    #[validate(required, max_length(255))]
    name: String,
    #[validate(required, max_length(100))]
    ceremony: String,
    /// The browser's answer, as JSON text.
    #[validate(required, max_length(20_000))]
    credential: String,
}

pub async fn edit(actor: Actor) -> laravel::Result<Page> {
    actor.user().authorize(UserPolicy::view, actor.user()).await?;

    let passkeys = PasskeyListQuery.handle(&actor).await?;

    Ok(inertia::render(
        "Settings/Passkeys",
        PasskeysEditProps {
            passkeys: passkeys.iter().map(PasskeyRow::from).collect(),
        },
    ))
}

/// What the page asks the browser for.
pub async fn create(actor: Actor) -> laravel::Result<Json<PasskeyCeremonyResource>> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    let started = StartPasskeyRegistrationAction.handle(&actor).await?;

    Ok(Json(started.into()))
}

pub async fn store(actor: Actor, Valid(input): Valid<StorePasskey>) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    RegisterPasskeyAction
        .handle(&actor, &input.ceremony, &input.name, &input.credential)
        .await?;

    inertia::flash("toast", Toast::success("Passkey added."))?;
    Ok(Redirect::back())
}

pub async fn destroy(actor: Actor, session: Session, Params(passkey): Params<Uuid>) -> laravel::Result<Redirect> {
    actor.user().authorize(UserPolicy::update, actor.user()).await?;

    DeletePasskeyAction.handle(&actor, passkey).await?;
    passkey_session::outlive(&session, passkey);

    inertia::flash("toast", Toast::success("Passkey removed."))?;
    Ok(Redirect::back())
}
