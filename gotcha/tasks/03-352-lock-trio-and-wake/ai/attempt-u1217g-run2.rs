use std::fs::File;
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::task::{Wake, Waker};

fn try_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(acquired) => Ok(acquired),
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(false),
        Err(e) => Err(e),
    }
}

fn try_shared(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(acquired) => Ok(acquired),
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    if try_exclusive(file)? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    if try_shared(file)? {
        file.unlock()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if try_exclusive(file)? {
        let len = file.metadata().map(|m| m.len());
        file.unlock()?;
        Ok((false, len?))
    } else {
        Ok((true, 0))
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

impl Default for WakeCounter {
    fn default() -> Self {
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
