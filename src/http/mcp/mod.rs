//! The app as MCP servers, so an AI client can act as the signed-in user. See `.ai/rules/mcp.md`.

mod access_control;
mod accounts;
mod app_info;
mod confirmation;
mod server;
mod tool;

use laravel::auth::EmailVerification;
use laravel::prelude::*;
use serde_json::Value;

use crate::features::access_control::Actor;
use crate::models::User;

pub use server::Server;
pub use tool::{Effect, Registered, Tool};

/// Who calls the signed-in server's tools.
pub struct Member {
    pub actor: Actor,
    pub verification: EmailVerification<User>,
}

/// Who calls the public server's tools: anyone.
pub struct Guest;

/// Every tool acts as the token's owner, through the policies, Actions, and Queries the pages use.
pub const APP: Server<Member> = Server {
    instructions: "Tools act as the signed-in user and can do only what that user can do in the app. \
        Read-only tools never change anything. A tool marked destructive first returns a summary and a \
        confirmation_token; show the summary to the user, and call the tool again with the token only \
        after they agree.",
    tools: &[
        Registered::signed_in::<accounts::ShowMyProfile>(),
        Registered::signed_in::<accounts::UpdateMyProfile>(),
        Registered::signed_in::<access_control::ListRoles>(),
        Registered::signed_in::<access_control::ListUsers>(),
        Registered::signed_in::<access_control::ListPermissions>(),
        Registered::signed_in::<access_control::CreateRole>(),
        Registered::signed_in::<access_control::DeleteRole>(),
        Registered::signed_in::<access_control::SyncUserRoles>(),
        Registered::signed_in::<access_control::SyncRolePermissions>(),
    ],
};

/// Read-only public facts, for clients with no account.
pub const PUBLIC: Server<Guest> = Server {
    instructions: "These tools are public and answer questions about the app without signing in. They \
        cannot see or change anyone's account. To act as a signed-in user, connect the address that \
        show_app_info returns as signed_in_server_url.",
    tools: &[Registered::public::<app_info::ShowAppInfo>()],
};

pub async fn app_server(
    actor: Actor,
    verification: EmailVerification<User>,
    Json(message): Json<Value>,
) -> laravel::Result<Response> {
    let owner = Some(actor.user().id);
    APP.answer(&Member { actor, verification }, owner, message).await
}

pub async fn public_server(Json(message): Json<Value>) -> laravel::Result<Response> {
    PUBLIC.answer(&Guest, None, message).await
}
