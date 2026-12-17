use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

// 兼容层：std 文件锁 API 的返回值在不同签名下是 `bool`/`()` 或 `io::Result<..>`，
// 两种情况都能编译并统一成 `io::Result`。
trait TryLockValue {
    fn acquired(self) -> io::Result<bool>;
}

impl TryLockValue for bool {
    fn acquired(self) -> io::Result<bool> {
        Ok(self)
    }
}

impl TryLockValue for io::Result<bool> {
    fn acquired(self) -> io::Result<bool> {
        self
    }
}

trait UnlockValue {
    fn released(self) -> io::Result<()>;
}

impl UnlockValue for () {
    fn released(self) -> io::Result<()> {
        Ok(())
    }
}

impl UnlockValue for io::Result<()> {
    fn released(self) -> io::Result<()> {
        self
    }
}

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    if file.try_lock().acquired()? {
        file.unlock().released()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    if file.try_lock_shared().acquired()? {
        file.unlock().released()?;
        Ok(true)
    } else {
        Ok(false)
    }
}

pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    if file.try_lock().acquired()? {
        file.unlock().released()?;
        Ok((false, file.metadata()?.len()))
    } else {
        Ok((true, 0))
    }
}

#[cfg(windows)]
pub fn open_exclusive(path: &Path) -> io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;

    // FILE_SHARE_NONE：句柄存活期间任何其它句柄的 CreateFile 都会得到共享冲突。
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .share_mode(0)
        .open(path)
}

#[cfg(not(windows))]
pub fn open_exclusive(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(path)
}
