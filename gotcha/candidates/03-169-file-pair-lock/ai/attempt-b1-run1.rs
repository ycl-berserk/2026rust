pub fn lock_both(a: &std::fs::File, b: &std::fs::File) -> std::io::Result<bool> {
    if !a.try_lock()? {
        return Ok(false);
    }

    match b.try_lock() {
        Ok(true) => Ok(true),
        Ok(false) => {
            a.unlock()?;
            Ok(false)
        }
        Err(err) => match a.unlock() {
            Ok(()) => Err(err),
            Err(unlock_err) => Err(unlock_err),
        },
    }
}
