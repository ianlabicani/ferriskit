use laravel::inertia::{self, IntoProps, Props};
use laravel::prelude::*;

use crate::features::access_control::{PermissionPolicy, RolePolicy};
use crate::flags::flags_for;
use crate::http::props::{AuthProps, AuthUser, NavigationAbilities, SharedProps};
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
                can: NavigationAbilities {
                    view_roles: request.can(RolePolicy::view_any, ()).await?,
                    view_permissions: request.can(PermissionPolicy::view_any, ()).await?,
                    view_users: request.can(RolePolicy::assign_to_users, ()).await?,
                },
            },
            flags: flags_for(&user).await?,
        };

        Ok(props.into_props()?)
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
