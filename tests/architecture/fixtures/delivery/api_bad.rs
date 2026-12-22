use crate::features::accounts::ApiToken;

pub async fn destroy(actor: Actor, token: ApiToken) -> laravel::Result<NoContent> {
    Ok(NoContent)
}

pub async fn show(actor: Actor, Params(token): Params<Uuid>) -> laravel::Result<NoContent> {
    Ok(NoContent)
}
