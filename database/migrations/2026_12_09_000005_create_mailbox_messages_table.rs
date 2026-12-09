use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("mailbox_messages", |table| {
            table.id();
            table.text("recipients");
            table.string("subject");
            table.text("text").nullable();
            table.text("html").nullable();
            table.timestamps();
        })
        .await
}
