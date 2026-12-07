use std::fs::File;
use std::io::{self, ErrorKind};

// 让代码同时适配 `try_lock` 返回 `Result<bool>` 与 `Result<()>` 的两种标准库签名。
#[allow(dead_code)]
trait LockAttempt {
    fn acquired(self) -> bool;
}

#[allow(dead_code)]
impl LockAttempt for () {
    fn acquired(self) -> bool {
        true
    }
}

#[allow(dead_code)]
impl LockAttempt for bool {
    fn acquired(self) -> bool {
        self
    }
}

fn map_attempt<T: LockAttempt>(result: io::Result<T>) -> io::Result<bool> {
    match result {
        Ok(value) => Ok(value.acquired()),
        Err(e) if e.kind() == ErrorKind::WouldBlock => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn try_lock_exclusive(file: &File) -> io::Result<bool> {
    map_attempt(file.try_lock())
}

pub fn lock_exclusive(file: &File) -> io::Result<()> {
    loop {
        match file.lock() {
            Err(e) if e.kind() == ErrorKind::Interrupted => continue,
            other => return other,
        }
    }
}

pub fn unlock(file: &File) -> io::Result<()> {
    file.unlock()
}
