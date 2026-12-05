pub fn lock_both(a: &std::fs::File, b: &std::fs::File) -> std::io::Result<bool> {
    // 第一步：非阻塞地尝试锁 a；被挡住就不碰 b。
    if !a.try_lock()? {
        return Ok(false);
    }

    // 第二步：非阻塞地尝试锁 b，并保证 a 的锁不泄漏。
    match b.try_lock() {
        Ok(true) => {
            // 两个锁都拿到了：立即释放两者（无论哪一步出错都继续释放另一个）。
            // 元组从左到右求值，故先解 b 再解 a。
            match (b.unlock(), a.unlock()) {
                (Ok(()), Ok(())) => Ok(true),
                (Err(e), _) | (Ok(()), Err(e)) => Err(e),
            }
        }
        Ok(false) => {
            // b 被挡住：必须解锁 a。
            a.unlock()?;
            Ok(false)
        }
        Err(e) => {
            // 其它错误：尽力解锁 a（忽略清理时的次生错误），再返回原始错误。
            let _ = a.unlock();
            Err(e)
        }
    }
}
