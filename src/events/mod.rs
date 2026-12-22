use laravel::event::Event;

use crate::models::User;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}

/// The password alone no longer proves who `user` is: it was reset, or two-factor was turned on. All it
/// had let in must end. Dispatched in the transaction that makes it so.
#[derive(Event)]
pub struct PasswordNoLongerEnough {
    pub user: User,
}
