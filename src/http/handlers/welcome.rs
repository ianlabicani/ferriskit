use laravel::inertia::{self, Page};

use crate::http::props::WelcomeProps;

pub async fn show() -> Page {
    inertia::render(
        "Welcome",
        WelcomeProps {
            laravel_version: laravel::VERSION,
        },
    )
}
