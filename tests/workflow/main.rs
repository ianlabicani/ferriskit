//! The commands that ship and review changes: `ship`, `review`, `review:audit`, `check:weakened`,
//! and `doctor`. Every git, gh, and agent process is faked, and a stray one fails the test.

mod doctor;
mod review;
mod ship;
mod support;
mod weakened;
