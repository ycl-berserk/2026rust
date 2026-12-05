use std::fs::File;
use std::io;

pub fn lock_both(a: &File, b: &File) -> io::Result<bool> {
    if !a.try_lock()? {
        return Ok(false);
    }

    match b.try_lock() {
        Ok(true) => {
            let res_b = b.unlock();
            let res_a = a.unlock();
            res_b.and(res_a)?;
            Ok(true)
        }
        Ok(false) => {
            a.unlock()?;
            Ok(false)
        }
        Err(err) => {
            let _ = a.unlock();
            Err(err)
        }
    }
}
