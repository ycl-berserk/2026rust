pub fn lock_both_shared(
    a: &std::fs::File,
    b: &std::fs::File,
) -> std::io::Result<bool> {
    // 第一步：给 a 加共享锁（非阻塞）。失败说明 a 被挡住，此时不碰 b。
    if !a.try_lock_shared()? {
        return Ok(false);
    }

    // 第二步：给 b 加共享锁。此处不能再用 `?`，否则 a 上的锁会泄漏。
    let b_acquired = match b.try_lock_shared() {
        Ok(acquired) => acquired,
        Err(e) => {
            // 其它错误：先释放已拿到的 a，再返回原始错误。
            let _ = a.unlock();
            return Err(e);
        }
    };

    if !b_acquired {
        // b 被挡住：必须解锁 a，然后返回 Ok(false)。
        a.unlock()?;
        return Ok(false);
    }

    // 两个锁都拿到了：立即释放两个锁。
    // 两个 unlock 都会真正执行（先把结果取出来），再依次检查错误。
    let first = a.unlock();
    let second = b.unlock();
    first?;
    second?;
    Ok(true)
}
