use std::sync::{Condvar, Mutex, MutexGuard};

fn lock_or_recover(m: &Mutex<bool>) -> MutexGuard<'_, bool> {
    match m.lock() {
        Ok(g) => g,
        Err(poisoned) => poisoned.into_inner(),
    }
}

pub fn wait_until(flag: &Mutex<bool>, cv: &Condvar) -> bool {
    // 先取锁再判断标志位，避免“检查与等待”之间的竞态：
    // 通知方只能在持有同一把锁时置位并 notify，因此
    // 要么我们在 wait 前就看到 true（无需等待），
    // 要么 notify 必然发生在我们进入 wait 之后（不会丢失唤醒）。
    let mut guard = lock_or_recover(flag);

    // while 循环吸收虚假唤醒以及与 flag 无关的通知：
    // 每次被唤醒后必须重新检查条件，条件不满足就继续等待。
    while !*guard {
        guard = match cv.wait(guard) {
            Ok(g) => g,
            // wait 返回时若持有被污染的锁，恢复 guard 继续循环，
            // 避免 panic 后留下不确定状态。
            Err(poisoned) => poisoned.into_inner(),
        };
    }

    true
}
