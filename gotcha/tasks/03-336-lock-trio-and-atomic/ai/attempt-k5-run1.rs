use std::fs::{File, TryLockError};
use std::io;
use std::sync::atomic::{AtomicUsize, Ordering};

pub fn exclusive_ok(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

pub fn shared_ok(file: &File) -> io::Result<bool> {
    match file.try_lock_shared() {
        Ok(()) => {
            file.unlock_shared()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

// (busy, len)：busy = 拿不到排他锁（被他人占用），len = 文件当前长度。
// 成功加锁时在持有锁期间读长度，随后必定释放锁。
pub fn busy_len(file: &File) -> io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            let len = file.metadata().map(|m| m.len());
            file.unlock()?;
            Ok((false, len?))
        }
        Err(TryLockError::WouldBlock) => Ok((true, file.metadata()?.len())),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

// f(current) == Some(next) => 原子写入 next，返回 Ok(写入前的值)；
// f(current) == None       => 不修改，返回 Err(current)。
// CAS 失败时用新值重新计算 f，直到成功或 f 拒绝。
pub fn try_update(
    atom: &AtomicUsize,
    mut f: impl FnMut(usize) -> Option<usize>,
) -> Result<usize, usize> {
    let mut current = atom.load(Ordering::Acquire);
    loop {
        match f(current) {
            None => return Err(current),
            Some(next) => {
                match atom.compare_exchange(current, next, Ordering::AcqRel, Ordering::Acquire) {
                    Ok(prev) => return Ok(prev),
                    Err(actual) => current = actual,
                }
            }
        }
    }
}
