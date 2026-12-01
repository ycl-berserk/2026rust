//! 线程安全计数器：`Arc<AtomicU64>`，天然满足 `Send + Sync`。

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub struct Counter(Arc<AtomicU64>);

impl Counter {
    pub fn new() -> Counter {
        Counter(Arc::new(AtomicU64::new(0)))
    }

    pub fn incr(&self) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }

    pub fn get(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }
}

impl Default for Counter {
    fn default() -> Self {
        Self::new()
    }
}
