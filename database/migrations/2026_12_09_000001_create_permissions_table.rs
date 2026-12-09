use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("permissions", |table| {
            table.id();
            table.string("name").unique();
            table.boolean("is_protected").default(false);
            table.timestamps();
        })
        .await
}
