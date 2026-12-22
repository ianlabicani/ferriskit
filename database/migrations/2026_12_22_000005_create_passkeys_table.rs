use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("passkeys", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("user_id")
                .index()
                .constrained()
                .cascade_on_delete();
            table.string("name");
            table.text("credential_id").unique();
            table.json("credential");
            table.timestamp("last_used_at").nullable();
            table.timestamps();
        })
        .await
}
