use std::fmt;

/// A broken FerrisKit rule: where, which rule, and how to fix it.
#[derive(Debug, PartialEq)]
pub struct Violation {
    pub file: String,
    pub item: String,
    pub rule: &'static str,
    pub fix: String,
}

impl fmt::Display for Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({}): {}\n    fix: {}", self.file, self.item, self.rule, self.fix)
    }
}
