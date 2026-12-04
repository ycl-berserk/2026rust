pub fn try_truncate(file: &std::fs::File) -> std::io::Result<bool> {
    // 非阻塞地尝试获取排他锁
    match file.try_lock()? {
        std::fs::TryLockResult::WouldBlock => {
            // 锁被占用：不动文件
            Ok(false)
        }
        std::fs::TryLockResult::Ok => {
            // 已持锁：清空文件，然后务必释放锁
            let truncated = file.set_len(0);
            let unlocked = file.unlock();
            truncated?;
            unlocked?;
            Ok(true)
        }
    }
}
