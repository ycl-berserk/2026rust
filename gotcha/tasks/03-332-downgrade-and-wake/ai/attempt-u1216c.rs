use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Wake, Waker};

pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 中毒恢复：write() 若返回 Err(PoisonError) 说明上次持锁时发生 panic，
    // 但守卫依然持有写锁，用 into_inner() 取出守卫即可继续使用。
    let mut guard = match lock.write() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };

    update(&mut *guard);

    // 原子降级：写锁直接转读锁，期间锁始终被持有，不给其他写者插入的机会。
    guard.downgrade()
}

#[derive(Debug, Default)]
pub struct WakeCounter {
    pub count: AtomicUsize,
}

impl WakeCounter {
    pub fn new() -> WakeCounter {
        WakeCounter {
            count: AtomicUsize::new(0),
        }
    }
}

impl Wake for WakeCounter {
    fn wake(self: Arc<Self>) {
        self.count.fetch_add(1, Ordering::SeqCst);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.count.fetch_add(1, Ordering::SeqCst);
    }
}

pub fn make_waker(counter: std::sync::Arc<WakeCounter>) -> Waker {
    Waker::from(counter)
}
