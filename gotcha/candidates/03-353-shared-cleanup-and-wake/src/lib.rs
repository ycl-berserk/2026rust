use std::fs::{File, TryLockError};
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Wake, Waker};

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    match a.try_lock_shared() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => return Ok(false),
        Err(TryLockError::Error(error)) => return Err(error),
    }

    match b.try_lock_shared() {
        Ok(()) => {
            a.unlock()?;
            b.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => {
            a.unlock()?;
            Ok(false)
        }
        Err(TryLockError::Error(error)) => {
            let _ = a.unlock();
            Err(error)
        }
    }
}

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

pub fn make_waker(counter: Arc<WakeCounter>) -> Waker {
    Waker::from(counter)
}
