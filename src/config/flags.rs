use laravel::config::Section;

/// Feature flags. See `.ai/rules/flags.md`.
#[derive(Debug, Clone, Section)]
pub struct Flags {
    /// Every flag starts switched on. CI's `Flags on` job runs the tests this way.
    #[env("FLAGS_ALL_ON", default = false)]
    pub all_on: bool,
    /// `doctor` warns about a flag added longer ago than this; 0 turns it off.
    #[env("FLAGS_STALE_DAYS", default = 30)]
    pub stale_days: i64,
}
