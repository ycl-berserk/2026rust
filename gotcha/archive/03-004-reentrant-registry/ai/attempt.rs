#![deny(unsafe_code)]

//! 线程安全、可重入的订阅注册表（`Registry`）。
//!
//! 设计要点：
//!
//! * 内部只有一把 `Mutex` 保护订阅表，**绝不在持锁状态下调用用户回调**：
//!   `emit` 先取好回调快照（`Arc` 克隆），立刻释放锁，再逐个调用。
//!   因此回调中可以自由 `subscribe` / `unsubscribe` / `emit`（包括递归 `emit`），
//!   不会死锁、不会重入同一把锁。
//! * 快照语义：回调中新增的订阅者不参与本次 `emit`；
//!   回调中取消的订阅者仍参与本次 `emit`（其回调被快照引用持有），下一次不再参与。
//! * 订阅表始终按 `(priority 降序, id 升序)` 有序存放，
//!   `emit` 取快照的顺序即为规定的调用顺序。
//! * 锁中毒（poison）通过 `PoisonError::into_inner` 继续使用内部数据，
//!   正常路径上不 panic；代码中不含 `unsafe`，只使用标准库。

use std::sync::{Arc, Mutex, MutexGuard};

/// 回调：`Fn(u32)`，可被多线程共享并并发调用。
type CallbackFn = dyn Fn(u32) + Send + Sync + 'static;
/// 回调的共享句柄：用于在 `emit` 快照中持有回调。
type Callback = Arc<CallbackFn>;

struct Entry {
    id: usize,
    priority: i32,
    callback: Callback,
}

#[derive(Default)]
struct State {
    /// 下一个可用 id，从 0 开始单调递增，永不复用。
    next_id: usize,
    /// 不变式：始终按 `(priority 降序, id 升序)` 有序。
    entries: Vec<Entry>,
}

/// 线程安全、可重入的订阅注册表。
///
/// 满足 `Send + Sync + 'static`，可用 `std::sync::Arc<Registry>` 共享给多个线程。
pub struct Registry {
    state: Mutex<State>,
}

impl Default for Registry {
    fn default() -> Self {
        Self::new()
    }
}

impl Registry {
    /// 创建一个空的注册表。
    pub fn new() -> Registry {
        Registry {
            state: Mutex::new(State::default()),
        }
    }

    /// 取内部状态锁；即使锁被毒化（其它线程曾持锁 panic）也继续使用数据，
    /// 保证不 panic、不中断服务。
    fn lock_state(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// 注册一个订阅者，返回唯一 id（从 0 开始递增）。
    ///
    /// 新注册的订阅者从**下一次** `emit` 起参与（不影响正在进行的 `emit` 快照）。
    pub fn subscribe(
        &self,
        priority: i32,
        callback: impl Fn(u32) + Send + Sync + 'static,
    ) -> usize {
        let mut state = self.lock_state();

        let id = state.next_id;
        state.next_id = state.next_id.wrapping_add(1);

        // 二分插入，保持 `(priority 降序, id 升序)` 的不变式。
        let pos = state.entries.partition_point(|entry| {
            entry.priority > priority || (entry.priority == priority && entry.id < id)
        });
        state.entries.insert(
            pos,
            Entry {
                id,
                priority,
                callback: Arc::new(callback),
            },
        );

        id
    }

    /// 取消订阅；未知 id 是空操作。
    ///
    /// 已经开始的 `emit` 快照持有回调副本，因此本次仍会调用该订阅者，
    /// 下一次 `emit` 起不再参与。
    pub fn unsubscribe(&self, id: usize) {
        let mut state = self.lock_state();
        if let Some(pos) = state.entries.iter().position(|entry| entry.id == id) {
            state.entries.remove(pos);
        }
    }

    /// 广播事件：按 `priority` 从大到小（相同则按订阅顺序，即 id 从小到大）调用订阅者。
    ///
    /// 本次调用的订阅者集合在 `emit` 开始时确定（快照）：
    /// 回调中新增的订阅者不参与本次 `emit`；回调中取消的订阅者仍参与本次 `emit`。
    ///
    /// 多个线程可并发 `emit`，每个 `emit` 都会完整调用自己的快照。
    pub fn emit(&self, value: u32) {
        // 1) 在调用任何回调之前确定本次的订阅者快照；
        // 2) 立刻释放锁（作用域结束）；
        // 3) 之后才逐个调用回调，所以回调中可以自由操作注册表、递归 emit。
        let snapshot: Vec<Callback> = {
            let state = self.lock_state();
            state
                .entries
                .iter()
                .map(|entry| Arc::clone(&entry.callback))
                .collect()
        };

        for callback in snapshot {
            // 显式取回调对象引用再调用，避免任何隐式转换/解引用歧义。
            let f: &CallbackFn = &*callback;
            f(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    type Log = Arc<Mutex<Vec<String>>>;

    fn push(log: &Log, item: &str) {
        log.lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .push(item.to_string());
    }

    fn take(log: &Log) -> Vec<String> {
        std::mem::take(&mut *log.lock().unwrap_or_else(|p| p.into_inner()))
    }

    #[test]
    fn registry_is_send_sync_static() {
        fn assert_traits<T: Send + Sync + 'static>() {}
        assert_traits::<Registry>();

        let registry = Arc::new(Registry::new());
        let handle = std::thread::spawn(move || {
            registry.subscribe(0, |_v: u32| {});
        });
        let _ = handle.join();
    }

    #[test]
    fn ids_start_at_zero_and_increase() {
        let registry = Registry::new();
        let a = registry.subscribe(0, |_v: u32| {});
        let b = registry.subscribe(0, |_v: u32| {});
        let c = registry.subscribe(-10, |_v: u32| {});
        assert_eq!((a, b, c), (0, 1, 2));

        registry.unsubscribe(999); // 未知 id：空操作
        let d = registry.subscribe(100, |_v: u32| {});
        assert_eq!(d, 3);
    }

    #[test]
    fn emits_in_priority_desc_then_id_asc_order() {
        let registry = Registry::new();
        let log = Arc::new(Mutex::new(Vec::new()));

        registry.subscribe(1, {
            let log = Arc::clone(&log);
            move |_v: u32| push(&log, "p1")
        });
        registry.subscribe(5, {
            let log = Arc::clone(&log);
            move |_v: u32| push(&log, "p5a")
        });
        registry.subscribe(5, {
            let log = Arc::clone(&log);
            move |_v: u32| push(&log, "p5b")
        });
        registry.subscribe(-3, {
            let log = Arc::clone(&log);
            move |_v: u32| push(&log, "pm3")
        });

        registry.emit(7);
        assert_eq!(take(&log), vec!["p5a", "p5b", "p1", "pm3"]);
    }

    #[test]
    fn snapshot_semantics_of_subscribe_and_unsubscribe() {
        let registry = Arc::new(Registry::new());
        let log = Arc::new(Mutex::new(Vec::new()));

        // A：id = 0，回调里新增 C（priority = 100）并取消自己。
        let r = Arc::clone(&registry);
        let l = Arc::clone(&log);
        let id_a = registry.subscribe(10, move |_v: u32| {
            push(&l, "A");
            let inner_log = Arc::clone(&l);
            r.subscribe(100, move |_v: u32| push(&inner_log, "C"));
            r.unsubscribe(0);
        });
        assert_eq!(id_a, 0);

        registry.subscribe(5, {
            let log = Arc::clone(&log);
            move |_v: u32| push(&log, "B")
        });

        registry.emit(0);
        // 本次快照 = {A, B}：C 不参与；A 取消自己但仍然被调用。
        assert_eq!(take(&log), vec!["A", "B"]);

        registry.emit(0);
        // 下一次 = {B, C}（C 优先级更高）；A 已取消。
        assert_eq!(take(&log), vec!["C", "B"]);

        registry.unsubscribe(999);
        registry.emit(0);
        assert_eq!(take(&log), vec!["C", "B"]);
    }

    #[test]
    fn reentrant_emit_and_mutation_do_not_deadlock() {
        let registry = Arc::new(Registry::new());
        let log = Arc::new(Mutex::new(Vec::new()));

        // 高优先级订阅者递归 emit
        let r = Arc::clone(&registry);
        let l = Arc::clone(&log);
        registry.subscribe(10, move |v: u32| {
            push(&l, &format!("A({v})"));
            if v == 1 {
                r.emit(2);
            }
        });

        let l = Arc::clone(&log);
        registry.subscribe(5, move |v: u32| {
            push(&l, &format!("B({v})"));
        });

        registry.emit(1);
        assert_eq!(
            take(&log),
            vec!["A(1)", "A(2)", "B(2)", "B(1)"]
        );
    }

    #[test]
    fn concurrent_emits_never_lose_callbacks() {
        let registry = Arc::new(Registry::new());
        let counter = Arc::new(AtomicUsize::new(0));

        let c = Arc::clone(&counter);
        registry.subscribe(0, move |_v: u32| {
            c.fetch_add(1, Ordering::SeqCst);
        });

        // 同时有人在订阅 / 退订，不影响正在进行的 emit。
        let churn = {
            let registry = Arc::clone(&registry);
            std::thread::spawn(move || {
                for _ in 0..200 {
                    let id = registry.subscribe(1, |_v: u32| {});
                    registry.unsubscribe(id);
                }
            })
        };

        let workers: Vec<_> = (0..4)
            .map(|_| {
                let registry = Arc::clone(&registry);
                std::thread::spawn(move || {
                    for i in 0..1000u32 {
                        registry.emit(i);
                    }
                })
            })
            .collect();

        let _ = churn.join();
        for worker in workers {
            let _ = worker.join();
        }

        assert_eq!(counter.load(Ordering::SeqCst), 4 * 1000);
    }
}
