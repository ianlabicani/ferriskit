//! Generated frontend files must match the Rust they come from.

use std::fs;
use std::path::Path;

use app::http::props;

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
