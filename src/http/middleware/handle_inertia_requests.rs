use laravel::inertia::{self, IntoProps, Props};
use laravel::prelude::*;

use crate::http::props::SharedProps;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let props = SharedProps {
            name: laravel::config().app.name.clone(),
            status: request
                .session()
                .ok()
                .and_then(|session| session.get::<String>("status")),
        };

        Ok(props.into_props()?)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
