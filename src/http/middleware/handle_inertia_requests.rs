use laravel::inertia::{self, IntoProps, Props};
use laravel::prelude::*;

use crate::http::props::{AuthProps, AuthUser, SharedProps};
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let user: Option<User> = request.user().await?;
        let props = SharedProps {
            name: laravel::config().app.name.clone(),
            status: request
                .session()
                .ok()
                .and_then(|session| session.get::<String>("status")),
            auth: AuthProps {
                user: user.as_ref().map(AuthUser::from),
            },
        };

        Ok(props.into_props()?)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
