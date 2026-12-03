use std::sync::{Condvar, Mutex};

pub fn wait_until(flag: &Mutex<bool>, cv: &Condvar) -> bool {
    let mut guard = flag.lock().unwrap();
    while !*guard {
        guard = cv.wait(guard).unwrap();
    }
    true
}
