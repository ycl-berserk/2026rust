pub fn busy_and_len(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(true) => {
            file.unlock()?;
            let len = file.metadata()?.len();
            Ok((false, len))
        }
        Ok(false) => Ok((true, 0)),
        Err(e) => Err(e),
    }
}
