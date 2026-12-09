use serde::Serialize;
use ts_rs::TS;

#[derive(Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WelcomeProps {
    pub laravel_version: &'static str,
}
