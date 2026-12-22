#[laravel::test]
async fn send_invoice(app: Application) -> laravel::Result<()> {
    let (_, token) = member(&[]).await?;

    confirmed(&app, &token, "send_invoice", json!({})).await;
    Ok(())
}
