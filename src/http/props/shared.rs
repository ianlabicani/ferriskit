use serde::Serialize;
use ts_rs::TS;

/// Props every page receives, from `HandleInertiaRequests::share`.
#[derive(Serialize, TS)]
pub struct SharedProps {
    pub name: String,
    pub status: Option<String>,
}
