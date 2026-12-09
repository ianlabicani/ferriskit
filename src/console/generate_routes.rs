use std::path::Path;

use laravel::Application;
use laravel::console::{Console, command};

use crate::http::route_helpers::{self, HEADER, ROUTES_DIR};

/// Write typed URL helpers for the app's routes to resources/js/routes.
#[command("routes:generate")]
pub async fn generate_routes(app: &Application, console: &mut Console) -> laravel::Result<()> {
    let dir = laravel::config().app.base_path.join(ROUTES_DIR);
    let files = route_helpers::for_app(app);

    for stale in generated_files(&dir)? {
        let relative = stale
            .strip_prefix(&dir)
            .unwrap_or(&stale)
            .to_string_lossy()
            .replace('\\', "/");
        if !files.contains_key(&relative) {
            std::fs::remove_file(&stale)?;
        }
    }
    for (file, contents) in &files {
        let path = dir.join(file);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, contents)?;
    }
    console.success(format!("Wrote {} route file(s) to {ROUTES_DIR}.", files.len()));

    Ok(())
}

/// Every `.ts` file under `dir` that starts with the generated header.
pub fn generated_files(dir: &Path) -> std::io::Result<Vec<std::path::PathBuf>> {
    let mut found = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(found);
    };
    for entry in entries {
        let path = entry?.path();
        if path.is_dir() {
            found.extend(generated_files(&path)?);
        } else if path.extension().is_some_and(|extension| extension == "ts")
            && std::fs::read_to_string(&path)?.starts_with(HEADER)
        {
            found.push(path);
        }
    }
    Ok(found)
}
