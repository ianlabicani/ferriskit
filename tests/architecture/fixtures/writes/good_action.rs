// As src/features/demo/actions.rs: an Action may write, one model at a time.
pub struct RenameRoleAction;

impl RenameRoleAction {
    pub async fn handle(&self, mut role: Role, name: &str) -> laravel::Result<Role> {
        create!(Role { name: "copy" }).await?;
        update!(role { name }).await?;
        role.permissions().sync([1, 2]).await?;
        Role::query().filter(Role::name.eq("old")).first_or_fail().await?.delete().await?;
        Ok(role)
    }
}
