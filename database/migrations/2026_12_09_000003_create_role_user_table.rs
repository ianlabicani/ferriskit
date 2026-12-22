use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("role_user", |table| {
            table.foreign_uuid("role_id").constrained().cascade_on_delete();
            table.foreign_uuid("user_id").constrained().cascade_on_delete();

            table.unique(["role_id", "user_id"]);
        })
        .await
}
