use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("app_grants", |table| {
            table.uuid("id").primary();
            table
                .foreign_uuid("user_id")
                .index()
                .constrained()
                .cascade_on_delete();
            table
                .foreign_uuid("app_client_id")
                .index()
                .constrained()
                .cascade_on_delete();
            table.text("redirect_uri");
            table.string("code_challenge");
            table.uuid("refresh_id").nullable();
            table.timestamp("last_used_at").nullable();
            table.timestamp("expires_at");
            table.timestamps();
        })
        .await
}
