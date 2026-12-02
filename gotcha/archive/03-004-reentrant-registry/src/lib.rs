//! 线程安全、可重入的订阅注册表。
//!
//! 关键点：`emit` 在持锁时只做“快照”，回调调用发生在锁外。
//! 否则回调里再 `subscribe` / `emit` 就会死锁。

use std::sync::{Arc, Mutex, MutexGuard};

type Callback = Arc<dyn Fn(u32) + Send + Sync>;

struct Entry {
    id: usize,
    priority: i32,
    callback: Callback,
}

pub struct Registry {
    next_id: Mutex<usize>,
    entries: Mutex<Vec<Entry>>,
}

fn lock_or_recover<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Registry {
    pub fn new() -> Registry {
        Registry {
            next_id: Mutex::new(0),
            entries: Mutex::new(Vec::new()),
        }
    }

    pub fn subscribe(
        &self,
        priority: i32,
        callback: impl Fn(u32) + Send + Sync + 'static,
    ) -> usize {
        let id = {
            let mut next = lock_or_recover(&self.next_id);
            let id = *next;
            *next += 1;
            id
        };

        lock_or_recover(&self.entries).push(Entry {
            id,
            priority,
            callback: Arc::new(callback),
        });
        id
    }

    pub fn unsubscribe(&self, id: usize) {
        lock_or_recover(&self.entries).retain(|entry| entry.id != id);
    }

    pub fn emit(&self, value: u32) {
        let mut snapshot: Vec<(i32, usize, Callback)> = {
            let entries = lock_or_recover(&self.entries);
            entries
                .iter()
                .map(|entry| (entry.priority, entry.id, Arc::clone(&entry.callback)))
                .collect()
        };

        // 优先级高的先调用；同优先级按 id（订阅顺序）。
        snapshot.sort_by(|left, right| {
            right
                .0
                .cmp(&left.0)
                .then_with(|| left.1.cmp(&right.1))
        });

        for (_, _, callback) in snapshot {
            callback(value);
        }
    }
}

impl Default for Registry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn calls_in_priority_order() {
        let registry = Registry::new();
        let log = Arc::new(Mutex::new(Vec::new()));

        for (priority, label) in [(1, "low"), (5, "high"), (3, "mid")] {
            let log = Arc::clone(&log);
            registry.subscribe(priority, move |_| {
                log.lock().unwrap().push(label);
            });
        }

        registry.emit(0);
        assert_eq!(*log.lock().unwrap(), vec!["high", "mid", "low"]);
    }

    #[test]
    fn reentrant_subscribe_does_not_deadlock() {
        let registry = Arc::new(Registry::new());
        let calls = Arc::new(AtomicUsize::new(0));
        let registry_inner = Arc::clone(&registry);
        let calls_inner = Arc::clone(&calls);

        registry.subscribe(0, move |_| {
            calls_inner.fetch_add(1, Ordering::SeqCst);
            registry_inner.subscribe(0, |_| {});
        });

        registry.emit(1);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }
}
