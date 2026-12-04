// 返回值含义：(是否忙, 文件字节数)
pub fn is_busy_tuple(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    let len = file.metadata()?.len();
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok((false, len))
        }
        Err(std::fs::TryLockError::WouldBlock) => Ok((true, len)),
        Err(e) => Err(e.into()),
    }
}
