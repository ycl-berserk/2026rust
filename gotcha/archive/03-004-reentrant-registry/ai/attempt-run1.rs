//! 线程安全、可重入的订阅注册表。
//!
//! 实现要点：
//! * 全部可变状态放在单个 `Mutex` 中，锁只在极短的临界区内持有；
//! * `emit` 在持锁时取出订阅者快照（`Arc` 克隆回调）并按要求排序，随后**释放锁**再逐个
//!   调用回调。因此回调里可以任意调用 `subscribe` / `unsubscribe` / `emit`（含递归），
//!   不会死锁，也不会受本次 `emit` 期间增删的影响（集合已在开始时确定）；
//! * 回调以 `Arc<dyn Fn(u32) + Send + Sync>` 形式存留，快照期间被 `unsubscribe` 的订阅者
//!   仍会被本次 `emit` 调用到；
//! * 所有加锁都用 `unwrap_or_else(PoisonError::into_inner)`，锁中毒后照常工作；
//! * 全程不使用 `unsafe`，正常路径不 `panic`（不 `unwrap`、不索引、不整数溢出）。

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// 订阅回调的共享句柄（便于在释放锁后仍能安全调用）。
type Callback = Arc<dyn Fn(u32) + Send + Sync + 'static>;

struct Entry {
    priority: i32,
    callback: Callback,
}

#[derive(Default)]
struct State {
    next_id: usize,
    entries: HashMap<usize, Entry>,
}

pub struct Registry {
    state: Mutex<State>,
}

impl Registry {
    /// 创建空的注册表。
    pub fn new() -> Registry {
        Registry {
            state: Mutex::new(State::default()),
        }
    }

    /// 获取内部锁；即使锁已中毒也返回可用的守卫。
    #[inline]
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// 注册一个订阅者，返回唯一 id（从 0 开始递增）。
    pub fn subscribe(
        &self,
        priority: i32,
        callback: impl Fn(u32) + Send + Sync + 'static,
    ) -> usize {
        let callback: Callback = Arc::new(callback);
        let mut state = self.lock();

        // 分配唯一 id：优先使用递增计数器；计数器回绕（极端情况）时跳过仍被占用的 id，
        // 保证 id 唯一且不 panic、不死循环于实际可达状态。
        let id = loop {
            let candidate = state.next_id;
            state.next_id = state.next_id.wrapping_add(1);
            if !state.entries.contains_key(&candidate) {
                break candidate;
            }
        };

        state.entries.insert(id, Entry { priority, callback });
        id
    }

    /// 取消订阅；未知 id 为空操作。
    pub fn unsubscribe(&self, id: usize) {
        let mut state = self.lock();
        let _ = state.entries.remove(&id);
    }

    /// 广播事件：按 priority 从大到小、priority 相同时按 id 从小到大调用订阅者。
    pub fn emit(&self, value: u32) {
        // 第一阶段：在锁内确定本次 emit 的订阅者集合（快照），并完成排序。
        let mut snapshot: Vec<(i32, usize, Callback)> = {
            let state = self.lock();
            state
                .entries
                .iter()
                .map(|(&id, entry)| (entry.priority, id, Arc::clone(&entry.callback)))
                .collect()
        };
        snapshot.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));

        // 第二阶段：不持锁地调用回调，允许重入与并发 emit。
        for (_, _, callback) in snapshot {
            (callback)(value);
        }
    }
}

impl Default for Registry {
    fn default() -> Registry {
        Registry::new()
    }
}

// Registry 为 Send + Sync + 'static：其唯一字段 Mutex<State> 要求 State: Send，
// 而 State 内部持有的是 Arc<dyn Fn(u32) + Send + Sync>，满足条件。
