use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.uuid("id").primary();
            table.string("name").unique();
            table.boolean("is_protected").default(false);
            table.timestamps();
        })
        .await
}
