use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("app_clients", |table| {
            table.timestamp("approved_at").nullable();
        })
        .await
}
