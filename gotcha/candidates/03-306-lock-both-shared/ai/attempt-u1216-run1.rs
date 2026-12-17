pub fn lock_both_shared(
    a: &std::fs::File,
    b: &std::fs::File,
) -> std::io::Result<bool> {
    // 第一把锁：失败(被挡住)时不碰 b；出错时也没有任何锁需要释放。
    match a.try_lock_shared() {
        Ok(true) => {}
        Ok(false) => return Ok(false),
        Err(e) => return Err(e),
    }

    // 第二把锁：无论结果如何，a 的锁都必须释放。
    match b.try_lock_shared() {
        Ok(true) => {
            // 两个锁都拿到了：立即解锁，且两个 unlock 都要尝试。
            let unlock_b = b.unlock();
            let unlock_a = a.unlock();
            unlock_b?;
            unlock_a?;
            Ok(true)
        }
        Ok(false) => {
            // b 被挡住：释放 a，报告未拿到。
            a.unlock().map(|_| false)
        }
        Err(e) => {
            // 其它错误：清理已拿到的 a，再返回原始错误。
            let _ = a.unlock();
            Err(e)
        }
    }
}
