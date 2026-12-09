pub async fn index(actor: Actor) -> laravel::Result<Page> {
    actor.user().authorize(RolePolicy::view_any, ()).await?;
    let roles = AssignableRoleListQuery.handle().await?;
    Ok(inertia::render("Settings/Roles/Index", roles))
}

pub async fn store(actor: Actor, Valid(input): Valid<StoreRole>) -> laravel::Result<Redirect> {
    CreateRoleAction.handle(&input.name).await?;
    actor.user().authorize(RolePolicy::create, ()).await?;
    Ok(Redirect::back())
}

pub async fn update(actor: Actor, role: Role, Valid(input): Valid<UpdateRole>) -> laravel::Result<Redirect> {
    actor.user().authorize(RolePolicy::update, ()).await?;
    UpdateRoleAction.handle(role, &input.name).await?;
    SyncRolePermissionsAction.handle(&role, &[]).await?;
    Ok(Redirect::back())
}
