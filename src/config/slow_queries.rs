use laravel::config::Section;

/// Logs a database query that takes longer than this, in milliseconds; 0 turns it off.
#[derive(Debug, Clone, Section)]
pub struct SlowQueries {
    #[env("SLOW_QUERIES_MS", default = 500)]
    pub threshold_ms: i64,
}
