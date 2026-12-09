// As src/features/demo/actions.rs: bulk writes skip hooks, so even an Action may not use them.
pub struct PurgeRolesAction;

impl PurgeRolesAction {
    pub async fn handle(&self) -> laravel::Result<()> {
        update!(Role::query().filter(Role::is_protected.eq(false)) { name: "x" }).await?;
        Role::query().filter(Role::name.eq("old")).delete().await?;
        Role::upsert(rows, [Role::name], [Role::name]).await?;
        Role::factory().count(2).insert().await?;
        Ok(())
    }
}
