use std::sync::Mutex;

pub fn increment(counter: &Mutex<i32>) -> i32 {
    let mut guard = match counter.lock() {
        Ok(guard) => guard,
        Err(poisoned) => {
            counter.clear_poison();
            poisoned.into_inner()
        }
    };
    *guard += 1;
    *guard
}
