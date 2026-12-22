use laravel::console::{Console, command};
use laravel::feature;
use laravel::prelude::*;
use laravel::str::Uuid;

use crate::flags::switch_for_everyone;
use crate::models::User;

/// Switch a flag on or off, for everyone or for one user.
#[command("flag")]
pub async fn flag(
    /// The flag's name, such as new-checkout.
    name: String,
    #[arg(value_parser = ["on", "off"])] state: String,
    /// Switch it only for the user with this id.
    #[arg(long)]
    user: Option<Uuid>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let known: Vec<String> = feature::defined()
        .map(|flag| flag.name().to_string())
        .filter(|flag| flag != "released")
        .collect();
    let Some(flag) = feature::find(&name).filter(|_| known.contains(&name)) else {
        let known = if known.is_empty() {
            "none".to_string()
        } else {
            known.join(", ")
        };
        console.error(format!(
            "There is no flag \"{name}\". The flags in src/flags.rs: {known}."
        ));
        return Ok(1);
    };

    let on = state == "on";
    let who = match user {
        None => {
            switch_for_everyone(flag, on).await?;
            "everyone".to_string()
        }
        Some(id) => {
            let Some(user) = User::find(id).await? else {
                console.error(format!("There is no user {id}."));
                return Ok(1);
            };
            if on {
                user.features().activate(flag).await?;
            } else {
                user.features().deactivate(flag).await?;
            }
            user.email
        }
    };
    console.success(format!("{name} is {state} for {who}."));

    Ok(0)
}
