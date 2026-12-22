//! Apps a user lets act for them through OAuth, such as an AI assistant. See
//! `.ai/rules/features/connected-apps.md`.

mod actions;
mod models;
mod queries;
mod redirect_uri;

pub use actions::{
    AppCredential, ApproveAppAction, DeleteEndedAppGrantsAction, DeleteUnapprovedAppClientsAction,
    DisconnectAllAppsAction, DisconnectAppAction, IssueAppTokensAction, RecordAppUseAction, RegisterAppClientAction,
};
pub use models::{ACCESS_TOKEN_MINUTES, AppClient, AppClientFactory, AppGrant, AppGrantFactory};
pub use queries::{AppClientQuery, AppGrantByAccessTokenQuery, ConnectedApp, ConnectedAppListQuery};
pub use redirect_uri::RedirectUri;
