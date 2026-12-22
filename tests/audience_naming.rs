//! URLs and page folders are named for the resource, never for who uses them: the policy decides who
//! may open a page, and that changes without the URL changing. See `.ai/rules/routes.md`.

use laravel::testing::prelude::*;

/// Add your project's own role names.
const AUDIENCES: [&str; 22] = [
    "admin",
    "admins",
    "administrator",
    "administrators",
    "superadmin",
    "super-admin",
    "backoffice",
    "back-office",
    "staff",
    "employee",
    "employees",
    "manager",
    "managers",
    "moderator",
    "moderators",
    "operator",
    "operators",
    "supervisor",
    "supervisors",
    "owner",
    "owners",
    "superuser",
];
/// Names that are the resource itself, such as `staff` in an HR app, each with the reason.
const EXCEPTIONS: [(&str, &str); 0] = [];

fn audience_in(path: &str) -> Option<String> {
    path.to_lowercase()
        .split('/')
        .find(|part| AUDIENCES.contains(part) && !EXCEPTIONS.iter().any(|(name, _)| name == part))
        .map(str::to_string)
}

#[laravel::test]
async fn routes_and_pages_are_named_for_the_resource_not_the_audience(app: Application) {
    let routes = app
        .routes()
        .iter()
        .filter(|route| route.handler.starts_with("app::"))
        .map(|route| route.uri.clone());
    let pages = walkdir::WalkDir::new(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/js/pages"))
        .into_iter()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_dir())
        .map(|entry| {
            entry
                .path()
                .display()
                .to_string()
                .replace(env!("CARGO_MANIFEST_DIR"), "")
        });
    let named: Vec<String> = routes
        .chain(pages)
        .filter_map(|path| audience_in(&path).map(|audience| (path, audience)))
        .map(|(path, audience)| format!("{path} names an audience ({audience}); name it for the resource"))
        .collect();

    assert!(named.is_empty(), "{}", named.join("\n"));
}

#[test]
fn an_audience_is_a_whole_part_of_the_path() {
    assert_eq!(audience_in("/staff/orders").as_deref(), Some("staff"));
    assert_eq!(audience_in("/pages/Admin").as_deref(), Some("admin"));
    assert_eq!(audience_in("/administration-fees"), None);
    assert_eq!(audience_in("/orders/{order}/manage"), None);
}
