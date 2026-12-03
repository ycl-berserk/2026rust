pub fn increment(counter: &std::sync::Mutex<i32>) -> i32 {
    let mut guard = match counter.lock() {
        Ok(guard) => guard,
        Err(poisoned) => poisoned.into_inner(),
    };
    *guard = guard.wrapping_add(1);
    *guard
}
