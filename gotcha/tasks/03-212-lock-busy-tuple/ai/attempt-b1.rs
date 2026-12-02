pub fn is_busy_tuple(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    // u64: 文件当前长度（字节数）
    let len = file.metadata()?.len();

    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok((false, len))
        }
        Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => Ok((true, len)),
        Err(err) => Err(err),
    }
}
