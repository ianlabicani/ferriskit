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
mod weakened;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}
