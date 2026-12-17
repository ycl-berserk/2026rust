use std::fs::File;
use std::io::{self, PipeReader, PipeWriter};

pub fn lock_both_shared(a: &File, b: &File) -> io::Result<bool> {
    // 依次尝试 a、b 的共享锁：任一被占用就整体放弃。
    if !a.try_lock_shared()? {
        return Ok(false);
    }

    if !b.try_lock_shared()? {
        // b 忙：必须先释放已经拿到的 a，再返回 false。
        let _ = a.unlock();
        return Ok(false);
    }

    // 两个共享锁都拿到了：逐个解锁（两个都尝试，再上报第一个错误）。
    let ra = a.unlock();
    let rb = b.unlock();
    ra?;
    rb?;
    Ok(true)
}

pub fn make_pipe() -> io::Result<(PipeReader, PipeWriter)> {
    // 标准库匿名管道：写端 drop 后读端读到 EOF。
    std::io::pipe()
}
