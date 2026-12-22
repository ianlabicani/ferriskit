use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;
use ts_rs::TS;

use crate::features::connected_apps::ConnectedApp;

/// The page where a user approves or denies an app.
#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AppAuthorizeProps {
    /// What the app calls itself; nobody checked it.
    pub app_name: String,
    /// Where the user goes after answering, which is checked.
    pub destination: String,
    pub request: AppRequest,
}

/// An app's request, which the page sends back with the user's answer. Field names are OAuth's.
#[derive(Serialize, TS)]
pub struct AppRequest {
    pub client_id: Uuid,
    pub redirect_uri: String,
    pub state: Option<String>,
    pub code_challenge: String,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AiAssistantsEditProps {
    pub mcp_url: String,
    pub public_mcp_url: String,
    pub connected_apps: Vec<ConnectedAppRow>,
}

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConnectedAppRow {
    pub id: Uuid,
    pub name: String,
    #[ts(type = "string")]
    pub approved_at: Timestamp,
    #[ts(type = "string | null")]
    pub last_used_at: Option<Timestamp>,
}

impl From<&ConnectedApp> for ConnectedAppRow {
    fn from(app: &ConnectedApp) -> Self {
        Self {
            id: app.client.id,
            name: app.client.name.clone(),
            approved_at: app.approved_at,
            last_used_at: app.last_used_at,
        }
    }
}
