use app::errors::DomainError;
use app::features::access_control::AccessControlError;
use laravel::http::StatusCode;

#[test]
fn a_broken_rule_becomes_a_field_error() {
    let invalid = AccessControlError::LastSuperAdminCannotBeRemoved.invalid_input();

    assert_eq!(
        invalid.errors().get("roles").map(|messages| messages.as_slice()),
        Some(["The last super admin cannot be removed.".to_string()].as_slice())
    );
}

#[test]
fn a_broken_rule_responds_unprocessable_when_unrendered() {
    let error = laravel::Error::from(AccessControlError::RoleIsInUse);

    assert_eq!(error.status(), StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        error.downcast_ref::<AccessControlError>(),
        Some(&AccessControlError::RoleIsInUse)
    );
}
