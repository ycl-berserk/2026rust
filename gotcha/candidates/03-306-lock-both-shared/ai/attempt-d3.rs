use std::fs::File;

pub fn lock_both_shared(a: &File, b: &File) -> std::io::Result<bool> {
    if !a.try_lock_shared()? {
        return Ok(false);
    }

    match b.try_lock_shared() {
        Ok(true) => {
            let rb = b.unlock();
            let ra = a.unlock();
            match (ra, rb) {
                (Err(e), _) => Err(e),
                (_, Err(e)) => Err(e),
                _ => Ok(true),
            }
        }
        Ok(false) => {
            let _ = a.unlock();
            Ok(false)
        }
        Err(e) => {
            let _ = a.unlock();
            Err(e)
        }
    }
}
