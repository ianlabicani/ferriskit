//! The OAuth server that connects apps such as AI assistants. See `.ai/rules/features/connected-apps.md`.

pub mod authorizations;
pub mod clients;
pub mod metadata;
pub mod tokens;

/// The one scope an app can be given: the MCP tools, as the user who approved it.
pub const SCOPE: &str = "mcp:use";
