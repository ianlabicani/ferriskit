pub fn configure() -> Application {
    Application::configure().with_errors(|errors, _| {
        errors.render(domain_error::<AccessControlError>);
        errors.render(expired_page);
    })
}
