pub fn is_busy_str(file: &std::fs::File) -> std::io::Result<&'static str> {
    match file.try_lock() {
        Ok(true) => {
            file.unlock()?;
            Ok("空闲")
        }
        Ok(false) => Ok("忙"),
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => Ok("忙"),
        Err(e) => Err(e),
    }
}
