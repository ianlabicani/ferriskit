use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("permission_role", |table| {
            table.foreign_uuid("permission_id").constrained().cascade_on_delete();
            table.foreign_uuid("role_id").constrained().cascade_on_delete();

            table.unique(["permission_id", "role_id"]);
        })
        .await
}
