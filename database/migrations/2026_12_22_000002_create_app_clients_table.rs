use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("app_clients", |table| {
            table.uuid("id").primary();
            table.string("name");
            table.jsonb("redirect_uris");
            table.timestamps();
        })
        .await
}
