//! Permissions: list, create, rename, delete. Shaped like `roles.rs`; see
//! `.ai/rules/handlers.md`.

use laravel::inertia::{self, Page};
use laravel::prelude::*;

use crate::features::access_control::{
    Actor, CreatePermissionAction, DeletePermissionAction, Permission, PermissionListQuery, PermissionPolicy,
    UpdatePermissionAction,
};
use crate::http::props::{
    PaginationProps, PermissionAbilities, PermissionIndexProps, PermissionRow, SearchFilters, Toast,
};

#[laravel::query]
pub struct PermissionFilters {
    #[validate(max_length(100))]
    search: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StorePermission {
    #[validate(required, max_length(255), unique(Permission::name))]
    name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePermission {
    #[validate(required, max_length(255), unique(Permission::name, ignore = route("permission")))]
    name: String,
}

pub async fn index(actor: Actor, Query(filters): Query<PermissionFilters>) -> laravel::Result<Page> {
    let user = actor.user();
    user.authorize(PermissionPolicy::view_any, ()).await?;

    let permissions = PermissionListQuery.handle(filters.search.as_deref(), None).await?;

    Ok(inertia::render(
        "Settings/Permissions/Index",
        PermissionIndexProps {
            permissions: permissions.items().iter().map(PermissionRow::from).collect(),
            pagination: PaginationProps::from(&permissions),
            filters: SearchFilters { search: filters.search },
            can: PermissionAbilities {
                create: user.can(PermissionPolicy::create, ()).await?,
                update: user.can(PermissionPolicy::update, ()).await?,
                delete: user.can(PermissionPolicy::delete, ()).await?,
            },
        },
    ))
}

pub async fn store(actor: Actor, Valid(input): Valid<StorePermission>) -> laravel::Result<Redirect> {
    actor.user().authorize(PermissionPolicy::create, ()).await?;

    CreatePermissionAction.handle(&input.name).await?;

    inertia::flash("toast", Toast::success("Permission created."))?;
    Ok(Redirect::back())
}

pub async fn update(
    actor: Actor,
    permission: Permission,
    Valid(input): Valid<UpdatePermission>,
) -> laravel::Result<Redirect> {
    actor.user().authorize(PermissionPolicy::update, ()).await?;

    UpdatePermissionAction.handle(permission, &input.name).await?;

    inertia::flash("toast", Toast::success("Permission renamed."))?;
    Ok(Redirect::back())
}

pub async fn destroy(actor: Actor, permission: Permission) -> laravel::Result<Redirect> {
    actor.user().authorize(PermissionPolicy::delete, ()).await?;

    DeletePermissionAction.handle(permission).await?;

    inertia::flash("toast", Toast::success("Permission deleted."))?;
    Ok(Redirect::back())
}
