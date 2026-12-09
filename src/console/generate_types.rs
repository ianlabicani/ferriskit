use laravel::console::{Console, command};

use crate::http::props::{TYPESCRIPT_PATH, typescript};

/// Write the TypeScript types for the Inertia props in src/http/props.
#[command("types:generate")]
pub async fn generate_types(console: &mut Console) -> laravel::Result<()> {
    let path = laravel::config().app.base_path.join(TYPESCRIPT_PATH);
    tokio::fs::write(&path, typescript()).await?;
    console.success(format!("Wrote {TYPESCRIPT_PATH}."));

    Ok(())
}
