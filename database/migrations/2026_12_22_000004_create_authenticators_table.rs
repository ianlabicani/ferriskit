use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("authenticators", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("user_id")
                .unique()
                .constrained()
                .cascade_on_delete();
            table.text("secret");
            table.text("recovery_codes").nullable();
            table.big_integer("last_step").nullable();
            table.timestamp("confirmed_at").nullable();
            table.timestamps();
        })
        .await
}
