pub fn lock_both_shared(
    a: &std::fs::File,
    b: &std::fs::File,
) -> std::io::Result<bool> {
    if !a.try_lock_shared()? {
        return Ok(false);
    }

    match b.try_lock_shared() {
        Ok(true) => {
            let ub = b.unlock();
            let ua = a.unlock();
            ub.and(ua).map(|_| true)
        }
        Ok(false) => a.unlock().map(|_| false),
        Err(e) => {
            let _ = a.unlock();
            Err(e)
        }
    }
}
