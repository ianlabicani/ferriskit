pub async fn store(auth: Auth<User>, Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    let user = RegisterUserAction.handle(&form.name, &form.email, &form.password).await?;
    auth.login(&user).await?;
    Ok(Redirect::to("/verify-email"))
}

pub async fn update(Valid(form): Valid<Register>) -> laravel::Result<Redirect> {
    RegisterUserAction.handle(&form.name, &form.email, &form.password).await?;
    Ok(Redirect::back())
}
