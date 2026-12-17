use std::fs::File;
use std::io;

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    // 1) 先尝试给 a 加共享锁；被挡住时完全不碰 b。
    if !a.try_lock_shared()? {
        return Ok(false);
    }

    // 2) a 已拿到，再尝试 b；所有退出路径都要释放 a。
    match b.try_lock_shared() {
        Ok(true) => {
            // 两个都拿到：立即全部解锁。
            let _ = a.unlock();
            let _ = b.unlock();
            Ok(true)
        }
        Ok(false) => {
            // b 被挡住：必须释放 a。
            let _ = a.unlock();
            Ok(false)
        }
        Err(e) => {
            // 其它错误：释放已拿到的 a，再返回错误。
            let _ = a.unlock();
            Err(e)
        }
    }
}
