use laravel::db::Transaction;

/// Apps approved before `approved_at` was kept were known only by their approvals, which are now cleared
/// away once they run out.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        "UPDATE app_clients SET approved_at = first.approved_at
         FROM (SELECT app_client_id, MIN(created_at) AS approved_at FROM app_grants GROUP BY app_client_id) AS first
         WHERE first.app_client_id = app_clients.id AND app_clients.approved_at IS NULL",
    )
    .statement()
    .await?;
    Ok(())
}
