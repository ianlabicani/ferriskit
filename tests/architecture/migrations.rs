//! A cascade deletes child rows in the database, where no model hook runs, so each one says why
//! that is safe. See `.ai/rules/migrations.md`.

use crate::violation::Violation;

pub const RULE: &str = "a foreign key cascades only with a recorded reason";

/// Migrations whose cascades are safe, each with the reason.
const SAFE_CASCADES: &[(&str, &str)] = &[
    (
        "create_permission_role_table",
        "a role in use, a granted permission, and protected ones refuse deletion in their own hooks",
    ),
    (
        "create_role_user_table",
        "the User and Role `deleting` hooks check the last super admin and roles in use first",
    ),
    ("create_api_tokens_table", "a token means nothing without its owner"),
    (
        "create_authenticators_table",
        "an authenticator means nothing without its owner",
    ),
    ("create_passkeys_table", "a passkey means nothing without its owner"),
    (
        "create_app_grants_table",
        "an approval means nothing without its user and its app",
    ),
];

pub fn check(file: &str, source: &str) -> Vec<Violation> {
    let cascades = source.contains("cascade_on_delete()");
    let recorded = SAFE_CASCADES.iter().any(|(table, _)| file.contains(table));
    if !cascades || recorded {
        return Vec::new();
    }
    vec![Violation {
        file: file.to_string(),
        item: "cascade_on_delete".to_string(),
        rule: RULE,
        fix: "use `.restrict_on_delete()`, or record in SAFE_CASCADES (tests/architecture/migrations.rs) why the \
              rows need no hook; see .ai/rules/migrations.md"
            .to_string(),
    }]
}

#[test]
fn an_unrecorded_cascade_is_refused() {
    let cascading = "table.foreign_uuid(\"order_id\").constrained().cascade_on_delete();";
    let restricted = "table.foreign_uuid(\"order_id\").constrained().restrict_on_delete();";
    let file = "database/migrations/2027_01_01_000000_create_payments_table.rs";

    assert_eq!(check(file, cascading).len(), 1);
    assert!(check(file, restricted).is_empty());
}
