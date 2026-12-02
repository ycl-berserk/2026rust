//! 组合题：多个独立部分，必须全部满足。


// ===== part 1: gotcha/tasks/03-122-lock-shared =====

// 1.89 的共享锁 / 排他锁；`try_lock*` 失败用 `TryLockError`。

use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_shared(file: &File) -> Result<bool, io::Error> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn lock_shared(file: &File) -> Result<(), io::Error> {
    file.lock_shared()
}

pub fn unlock(file: &File) -> Result<(), io::Error> {
    file.unlock()
}


// ===== part 2: gotcha/archive/03-004-reentrant-registry =====

// 线程安全、可重入的订阅注册表。
//
// 关键点：`emit` 在持锁时只做“快照”，回调调用发生在锁外。
// 否则回调里再 `subscribe` / `emit` 就会死锁。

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
