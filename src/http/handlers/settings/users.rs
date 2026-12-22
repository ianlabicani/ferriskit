//! Users, listed for assigning roles. Their accounts are managed elsewhere (M4).

pub mod roles;

use laravel::inertia::{self, Page};
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::features::access_control::{Actor, RolePolicy, UserRoleListQuery};
use crate::http::props::{AssignableRole, PaginationProps, UserFilters, UserRoleIndexProps, UserRoleRow};

#[laravel::query]
pub struct UserRoleFilters {
    #[validate(max_length(100))]
    search: Option<String>,
    role: Option<Uuid>,
}

pub async fn index(actor: Actor, Query(filters): Query<UserRoleFilters>) -> laravel::Result<Page> {
    actor.user().authorize(RolePolicy::assign_to_users, ()).await?;

    let user_roles = UserRoleListQuery
        .handle(filters.search.as_deref(), filters.role, None)
        .await?;

    Ok(inertia::render(
        "Settings/Users/Index",
        UserRoleIndexProps {
            users: user_roles.users.items().iter().map(UserRoleRow::from).collect(),
            pagination: PaginationProps::from(&user_roles.users),
            roles: user_roles.assignable.iter().map(AssignableRole::from).collect(),
            filters: UserFilters {
                search: filters.search,
                role: filters.role,
            },
        },
    ))
}
