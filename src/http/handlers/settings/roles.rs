//! Roles: list, create, rename, delete. The canonical resource handler; see
//! `.ai/rules/handlers.md`.

pub mod permissions;

use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::features::access_control::{
    Actor, CreateRoleAction, DeleteRoleAction, Role, RoleListQuery, RolePolicy, UpdateRoleAction,
};
use crate::http::props::{PaginationProps, RoleAbilities, RoleIndexProps, RoleRow, SearchFilters, Toast};

#[laravel::query]
pub struct RoleFilters {
    #[validate(max_length(100))]
    search: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreRole {
    #[validate(required, max_length(255), unique(Role::name))]
    name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateRole {
    #[validate(required, max_length(255), unique(Role::name, ignore = route("role")))]
    name: String,
}

pub async fn index(actor: Actor, Query(filters): Query<RoleFilters>) -> laravel::Result<Page> {
    let user = actor.user();
    user.authorize(RolePolicy::view_any, ()).await?;

    let roles = RoleListQuery.handle(filters.search.as_deref(), None).await?;

    Ok(inertia::render(
        "Settings/Roles/Index",
        RoleIndexProps {
            roles: roles.items().iter().map(RoleRow::from).collect(),
            pagination: PaginationProps::from(&roles),
            filters: SearchFilters { search: filters.search },
            can: RoleAbilities {
                create: user.can(RolePolicy::create, ()).await?,
                update: user.can(RolePolicy::update, ()).await?,
                delete: user.can(RolePolicy::delete, ()).await?,
                assign_permissions: user.can(RolePolicy::assign_permissions, ()).await?,
            },
        },
    ))
}

pub async fn store(actor: Actor, Valid(input): Valid<StoreRole>) -> laravel::Result<Redirect> {
    actor.user().authorize(RolePolicy::create, ()).await?;

    CreateRoleAction.handle(&input.name).await?;

    inertia::flash("toast", Toast::success("Role created."))?;
    Ok(Redirect::back())
}

pub async fn update(actor: Actor, role: Role, Valid(input): Valid<UpdateRole>) -> laravel::Result<Redirect> {
    actor.user().authorize(RolePolicy::update, ()).await?;

    UpdateRoleAction.handle(role, &input.name).await?;

    inertia::flash("toast", Toast::success("Role renamed."))?;
    Ok(Redirect::back())
}

pub async fn destroy(actor: Actor, role: Role) -> laravel::Result<Redirect> {
    actor.user().authorize(RolePolicy::delete, ()).await?;

    DeleteRoleAction.handle(role).await?;

    inertia::flash("toast", Toast::success("Role deleted."))?;
    Ok(Redirect::back())
}
