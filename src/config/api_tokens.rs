use laravel::config::Section;

/// How long an API token works, in days.
#[derive(Debug, Clone, Section)]
pub struct ApiTokens {
    #[env("API_TOKEN_LIFETIME_DAYS", default = 90)]
    pub lifetime_days: i64,
}
