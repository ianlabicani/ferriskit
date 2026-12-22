mod check;
mod doctor;
mod flag;
mod generate_routes;
mod generate_types;
mod git;
mod init;
mod inspire;
mod make;
mod review;
mod review_audit;
mod reviewers;
mod ship;
mod ship_lock;
mod weakened;
mod worktree;

use laravel::schedule::{self, Schedule};

use crate::features::connected_apps::DeleteUnapprovedAppClientsAction;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule.call(delete_unapproved_app_clients).daily();
}

async fn delete_unapproved_app_clients() -> laravel::Result<()> {
    DeleteUnapprovedAppClientsAction.handle().await
}
