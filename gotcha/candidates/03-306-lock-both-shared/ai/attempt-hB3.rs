pub fn lock_both_shared(a: &std::fs::File, b: &std::fs::File) -> std::io::Result<bool> {
    match a.try_lock_shared() {
        Ok(true) => {}
        Ok(false) => return Ok(false),
        Err(e) => return Err(e),
    }

    let second = b.try_lock_shared();
    let release_a = a.unlock();

    match second {
        Ok(true) => {
            let release_b = b.unlock();
            release_a?;
            release_b?;
            Ok(true)
        }
        Ok(false) => {
            release_a?;
            Ok(false)
        }
        Err(e) => Err(e),
    }
}
