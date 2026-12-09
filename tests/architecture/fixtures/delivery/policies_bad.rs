#[policy]
impl RolePolicy {
    /// A doc comment may say "super-admin".
    pub async fn view_any(user: &User) -> laravel::Result<bool> {
        Ok(user.roles().get().await?.iter().any(|role| role.name == SUPER_ADMIN))
    }

    pub async fn create(user: &User) -> laravel::Result<bool> {
        Ok(user.roles().query().filter(Role::name.eq("editor")).exists().await?)
    }

    pub async fn delete(user: &User) -> laravel::Result<bool> {
        has_permission(user, ManageRoles).await
    }
}
