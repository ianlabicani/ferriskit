// As src/features/demo/queries.rs: a Query only reads.
pub struct RoleListQuery;

impl RoleListQuery {
    pub async fn handle(&self, role: &Role) -> laravel::Result<Vec<Role>> {
        role.permissions().sync([1]).await?;
        Role::query().order_by(Role::name).get().await
    }
}
