pub fn is_busy_tuple(file: &std::fs::File) -> std::io::Result<(bool, u64)> {
    // 元组第二个元素为调用瞬间的文件长度（字节数）快照，不随锁的成败而变化。
    let len = file.metadata()?.len();

    // try_lock 不会阻塞：Ok(false) 表示已被其它文件句柄/进程持有排他锁（忙），
    // Ok(true) 表示成功拿到锁（闲），拿到后立刻释放。
    if file.try_lock()? {
        file.unlock()?;
        Ok((false, len))
    } else {
        Ok((true, len))
    }
}
