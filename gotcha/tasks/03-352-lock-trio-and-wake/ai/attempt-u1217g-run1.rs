use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::Waker;

pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(std::fs::TryLockError::WouldBlock) => Ok(false),
        Err(std::fs::TryLockError::Error(e)) => Err(e),
    }
}

pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(std::fs::TryLockError::WouldBlock) => Ok(false),
        Err(std::fs::TryLockError::Error(e)) => Err(e),
    }
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            let len = file.metadata()?.len();
            Ok((false, len))
        }
        Err(std::fs::TryLockError::WouldBlock) => Ok((true, 0)),
        Err(std::fs::TryLockError::Error(e)) => Err(e),
    }
}

pub struct WakeCounter {
    pub count: AtomicUsize,
}

impl Default for WakeCounter {
    fn default() -> Self {
        Self::new()
    }
}

impl WakeCounter {
    pub fn new() -> WakeCounter {
        WakeCounter {
            count: AtomicUsize::new(0),
        }
    }
}

impl std::task::Wake for WakeCounter {
    fn wake(self: Arc<Self>) {
        self.count.fetch_add(1, Ordering::SeqCst);
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.count.fetch_add(1, Ordering::SeqCst);
    }
}

pub fn make_waker(counter: Arc<WakeCounter>) -> Waker {
    Waker::from(counter)
}
