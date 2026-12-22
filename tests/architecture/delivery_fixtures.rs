use crate::delivery;
use crate::violation::Violation;

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!(
        "{}/tests/architecture/fixtures/delivery/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

fn items(violations: Vec<Violation>) -> Vec<String> {
    violations.into_iter().map(|violation| violation.item).collect()
}

#[test]
fn a_handler_authorizes_then_calls_one_use_case() {
    assert_eq!(
        items(delivery::handlers(
            "src/http/handlers/roles.rs",
            &fixture("handlers_good.rs")
        )),
        Vec::<String>::new()
    );
    assert_eq!(
        items(delivery::handlers(
            "src/http/handlers/roles.rs",
            &fixture("handlers_bad.rs")
        )),
        [
            "index: no PaginationProps",
            "store: CreateRoleAction before authorize",
            "update: UpdateRoleAction, SyncRolePermissionsAction",
        ]
    );
}

#[test]
fn a_guest_handler_runs_unauthorized_only_when_allowed_by_name() {
    assert_eq!(
        items(delivery::handlers(
            "src/http/handlers/registrations.rs",
            &fixture("handlers_guest.rs")
        )),
        ["update: RegisterUserAction before authorize"]
    );
}

#[test]
fn a_policy_decides_by_permission_never_by_role() {
    assert_eq!(
        items(delivery::policies(
            "src/features/demo/policies.rs",
            &fixture("policies_bad.rs")
        )),
        ["view_any: SUPER_ADMIN", "create: Role::name", "create: \"editor\""]
    );
}

#[test]
fn props_hold_no_models_and_no_secrets() {
    let models = ["User".to_string(), "Role".to_string(), "Permission".to_string()];
    assert_eq!(
        items(delivery::props(
            "src/http/props/account.rs",
            &fixture("props_bad.rs"),
            &models
        )),
        [
            "AccountProps.user: User",
            "AccountProps.roles: Role",
            "AccountProps.password",
            "AccountProps.api_token",
        ]
    );
}

#[test]
fn every_domain_error_is_rendered() {
    let errors = [("src/features/demo/errors.rs".to_string(), fixture("errors.rs"))];
    assert_eq!(
        items(delivery::registered_errors(&errors, &fixture("app.rs"))),
        ["BillingError"]
    );
}

#[test]
fn a_feature_rule_file_names_every_action_query_and_error() {
    let files: Vec<(String, String)> = ["actions.rs", "queries.rs", "errors.rs"]
        .iter()
        .map(|name| {
            (
                format!("src/features/widgets/{name}"),
                fixture(&format!("widgets/{name}")),
            )
        })
        .collect();
    assert_eq!(
        items(delivery::rule_file(
            "widgets",
            &files,
            ".ai/rules/features/widgets.md",
            &fixture("widgets.md")
        )),
        ["DeleteWidgetAction", "WidgetIsLocked"]
    );
}

#[test]
fn an_api_handler_binds_no_model() {
    assert_eq!(
        items(delivery::api_handlers(
            "src/http/handlers/api/v1/tokens.rs",
            &fixture("api_bad.rs"),
            &["ApiToken".to_string()]
        )),
        ["destroy: ApiToken"]
    );
}
