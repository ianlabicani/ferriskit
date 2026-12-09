// As src/routes/web.rs: registering a DELETE route is not a model write.
pub fn routes(route: &mut Router) {
    route.delete("/logout", sessions::destroy);
}
