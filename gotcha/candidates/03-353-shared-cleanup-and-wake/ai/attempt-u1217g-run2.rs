use std::fs::File;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Wake, Waker};

fn lock_miss<E: Into<io::Error>>(e: E) -> io::Result<bool> {
    let err = e.into();
    if err.kind() == io::ErrorKind::WouldBlock {
        Ok(false)
    } else {
        Err(err)
    }
}

fn release(f: &File) {
    let _ = f.unlock();
}

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    if let Err(e) = a.try_lock_shared() {
        return lock_miss(e);
    }
    if let Err(e) = b.try_lock_shared() {
        release(a);
        return lock_miss(e);
    }
    release(a);
    release(b);
    Ok(true)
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

impl Default for WakeCounter {
    fn default() -> WakeCounter {
        WakeCounter::new()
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
