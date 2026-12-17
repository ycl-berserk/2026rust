pub fn exclusive_ok(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock() {
        Ok(true) => {
            file.unlock()?;
            Ok(true)
        }
        Ok(false) => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn shared_ok(file: &std::fs::File) -> std::io::Result<bool> {
    match file.try_lock_shared() {
        Ok(true) => {
            file.unlock()?;
            Ok(true)
        }
        Ok(false) => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn busy_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(true) => {
            let len = file.metadata()?.len();
            file.unlock()?;
            Ok((false, len))
        }
        Ok(false) => Ok((true, 0)),
        Err(e) => Err(e),
    }
}

pub fn make_pipe(
) -> std::io::Result<(std::io::PipeReader, std::io::PipeWriter)> {
    std::io::pipe()
}
