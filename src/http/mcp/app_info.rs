use laravel::validation::Validate;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Effect, Guest, Tool};
use crate::config::domains::app_url;
use crate::http::resources::mcp::AppInfo;

#[derive(Deserialize, Validate)]
pub struct Nothing {}

pub struct ShowAppInfo;

impl Tool for ShowAppInfo {
    type Caller = Guest;
    type Input = Nothing;
    type Output = AppInfo;

    const NAME: &'static str = "show_app_info";
    const TITLE: &'static str = "Show app info";
    const DESCRIPTION: &'static str =
        "What this app is called, and the address to connect to act as a signed-in user. Needs no account.";
    const EFFECT: Effect = Effect::Reads;

    fn input() -> Value {
        json!({})
    }

    fn output() -> Value {
        json!({
            "name": { "type": "string" },
            "signed_in_server_url": {
                "type": "string",
                "description": "Connect this address with an API token to let an assistant act as you.",
            },
        })
    }

    async fn authorize(_: &Guest) -> laravel::Result<()> {
        Ok(())
    }

    async fn handle(_: &Guest, _: Nothing) -> laravel::Result<AppInfo> {
        let config = laravel::config();
        Ok(AppInfo {
            name: config.app.name.clone(),
            signed_in_server_url: app_url(&config, "/mcp"),
        })
    }
}
