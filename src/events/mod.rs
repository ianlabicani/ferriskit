use laravel::event::Event;

use crate::models::User;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}

/// Dispatched once the first right code turned a user's two-factor on.
#[derive(Event)]
pub struct TwoFactorTurnedOn {
    pub user: User,
}
