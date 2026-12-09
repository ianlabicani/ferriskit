//! Generated frontend files must match the Rust they come from.

use std::fs;
use std::path::Path;

use app::http::{props, route_helpers};

#[test]
fn typescript_types_are_up_to_date() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(props::TYPESCRIPT_PATH);
    let on_disk = fs::read_to_string(&path).unwrap_or_default();

    assert!(
        on_disk == props::typescript(),
        "{} is stale: run `laravel types:generate` after changing src/http/props",
        props::TYPESCRIPT_PATH
    );
}

#[laravel::test]
async fn route_helpers_are_up_to_date(app: laravel::Application) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join(route_helpers::ROUTES_DIR);
    let expected = route_helpers::for_app(&app);

    let mut stale: Vec<String> = expected
        .iter()
        .filter(|(file, contents)| fs::read_to_string(dir.join(file)).ok().as_ref() != Some(*contents))
        .map(|(file, _)| file.clone())
        .collect();
    stale.extend(
        walkdir::WalkDir::new(&dir)
            .into_iter()
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_file())
            .filter(|entry| {
                fs::read_to_string(entry.path()).is_ok_and(|contents| contents.starts_with(route_helpers::HEADER))
            })
            .map(|entry| {
                entry
                    .path()
                    .strip_prefix(&dir)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/")
            })
            .filter(|file| !expected.contains_key(file)),
    );

    assert!(
        stale.is_empty(),
        "{} has stale files {stale:?}: run `laravel routes:generate` after changing routes",
        route_helpers::ROUTES_DIR
    );
}
