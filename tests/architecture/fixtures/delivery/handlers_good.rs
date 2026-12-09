pub async fn index(actor: Actor, Query(filters): Query<RoleFilters>) -> laravel::Result<Page> {
    let user = actor.user();
    user.authorize(RolePolicy::view_any, ()).await?;
    let roles = RoleListQuery.handle(filters.search.as_deref()).await?;
    Ok(inertia::render("Settings/Roles/Index", RoleIndexProps { pagination: PaginationProps::from(&roles) }))
}

pub async fn store(actor: Actor, Valid(input): Valid<StoreRole>) -> laravel::Result<Redirect> {
    actor.user().authorize(RolePolicy::create, ()).await?;
    CreateRoleAction.handle(&input.name).await?;
    Ok(Redirect::back())
}

pub async fn show() -> Page {
    inertia::render("Dashboard", ())
}
