//! 1.91 的 `Duration::from_hours` / `from_mins`。

use std::time::Duration;

pub const fn hours(n: u64) -> Duration {
    Duration::from_hours(n)
}

pub const fn mins(n: u64) -> Duration {
    Duration::from_mins(n)
}
