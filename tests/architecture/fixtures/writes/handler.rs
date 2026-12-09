// As src/http/handlers/roles.rs: delivery code never writes and never trusts an actor by hand.
pub async fn destroy(role: Role, user: User) -> laravel::Result<()> {
    create!(Role { name: "x" }).await?;
    update!(role { name: "y" }).await?;
    role.delete().await?;
    user.roles().attach([1]).await?;
    let _actor = Actor::trusted(user);
    Ok(())
}
