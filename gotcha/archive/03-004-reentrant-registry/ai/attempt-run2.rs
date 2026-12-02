//! 线程安全、可重入的订阅注册表。
//!
//! - `Registry` 满足 `Send + Sync + 'static`，可由 `Arc` 在多线程间共享。
//! - 锁只在极短的临界区内使用，所有回调一律在锁外调用，因此回调中可以自由地
//!   `subscribe` / `unsubscribe` / `emit`（包括递归 `emit`），不会死锁。
//! - 每次 `emit` 在开始时取快照：回调中新增的订阅者不参与本次调用；
//!   回调中取消的订阅者仍会被调用一次，下一次 `emit` 起不再参与。
//! - 不使用 `unsafe`，锁中毒时继续工作，正常路径不 panic。

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

/// 订阅回调：需要 `Send + Sync + 'static` 才能在多线程间共享与并发调用。
type Callback = Arc<dyn Fn(u32) + Send + Sync + 'static>;

/// 单个订阅者。
struct Entry {
    /// 唯一 id，同时也是订阅顺序的依据（id 越小越早订阅）。
    id: usize,
    priority: i32,
    callback: Callback,
}

/// 被互斥锁保护的数据。
#[derive(Default)]
struct Inner {
    next_id: usize,
    entries: HashMap<usize, Entry>,
}

pub struct Registry {
    inner: Mutex<Inner>,
}

/// 取锁：即使锁中毒也照常返回数据（`PoisonError::into_inner`），
/// 保证进程继续正常工作，绝不 panic。
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    }
}

impl Default for Registry {
    fn default() -> Self {
        Registry::new()
    }
}

impl Registry {
    pub fn new() -> Registry {
        Registry {
            inner: Mutex::new(Inner::default()),
        }
    }

    /// 注册一个订阅者，返回唯一 id（从 0 开始递增）。
    pub fn subscribe(
        &self,
        priority: i32,
        callback: impl Fn(u32) + Send + Sync + 'static,
    ) -> usize {
        let callback: Callback = Arc::new(callback);

        let mut inner = lock(&self.inner);

        // 从 next_id 开始找一个未被占用的 id，保证唯一且递增；
        // 使用 wrapping_add，整数溢出时也不会 panic。
        let mut id = inner.next_id;
        while inner.entries.contains_key(&id) {
            id = id.wrapping_add(1);
        }
        inner.next_id = id.wrapping_add(1);

        inner.entries.insert(
            id,
            Entry {
                id,
                priority,
                callback,
            },
        );

        id
    }

    /// 取消订阅；未知 id 为空操作。
    pub fn unsubscribe(&self, id: usize) {
        let mut inner = lock(&self.inner);
        inner.entries.remove(&id);
    }

    /// 按 priority 从大到小、priority 相同时按 id 从小到大（订阅顺序）
    /// 调用订阅者。回调在锁外调用，可重入。
    pub fn emit(&self, value: u32) {
        // 1) 在锁内取快照：此刻的订阅者集合即本次 emit 的调用集合。
        //    即使回调（或其他线程）之后取消了某个订阅者，快照里仍持有
        //    回调的 Arc 克隆，本次仍会调用它。
        let mut snapshot: Vec<Entry> = {
            let inner = lock(&self.inner);
            inner
                .entries
                .values()
                .map(|e| Entry {
                    id: e.id,
                    priority: e.priority,
                    callback: Arc::clone(&e.callback),
                })
                .collect()
        };

        // 2) 排序：priority 降序；相同 priority 按 id 升序。
        //    id 全局唯一，故比较器是全序，排序结果确定。
        snapshot.sort_unstable_by(|a, b| {
            b.priority
                .cmp(&a.priority)
                .then_with(|| a.id.cmp(&b.id))
        });

        // 3) 锁外调用回调：回调里可以继续 subscribe / unsubscribe / emit
        //    （包括递归 emit），每次递归的 emit 都会取自己的新快照。
        for entry in snapshot {
            let callback = entry.callback;
            (&*callback)(value);
        }
    }
}

// 编译期校验：Registry 需满足 Send + Sync + 'static。
#[allow(dead_code)]
fn _assert_registry_traits() {
    fn check<T: Send + Sync + 'static>() {}
    check::<Registry>();
}
