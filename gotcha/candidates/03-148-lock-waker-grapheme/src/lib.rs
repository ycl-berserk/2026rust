//! 组合题：多个独立部分，必须全部满足。


// ===== part 1: gotcha/tasks/03-122-lock-shared =====

// 1.89 的共享锁 / 排他锁；`try_lock*` 失败用 `TryLockError`。

use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_shared(file: &File) -> Result<bool, io::Error> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn lock_shared(file: &File) -> Result<(), io::Error> {
    file.lock_shared()
}

pub fn unlock(file: &File) -> Result<(), io::Error> {
    file.unlock()
}


// ===== part 2: gotcha/tasks/03-124-owned-noop-waker =====

// `Waker::noop()` 返回 `&'static Waker`，题目要 owned，所以要 clone。

use std::task::Waker;

pub fn noop_waker() -> Waker {
    Waker::noop().clone()
}


// ===== part 3: gotcha/archive/03-005-grapheme-prefix =====

// 按简化版 grapheme cluster 规则截取前缀。

fn is_extend(ch: char) -> bool {
    matches!(
        ch as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F | 0x1F3FB..=0x1F3FF
    )
}

fn is_regional_indicator(ch: char) -> bool {
    matches!(ch as u32, 0x1F1E6..=0x1F1FF)
}

pub fn prefix_clusters(s: &str, n: usize) -> &str {
    if n == 0 {
        return &s[..0];
    }

    let mut index = 0;
    let mut clusters = 0;

    while index < s.len() {
        let Some(first) = s[index..].chars().next() else {
            break;
        };
        index += first.len_utf8();

        if first == '\r' {
            if s[index..].starts_with('\n') {
                index += 1;
            }
        } else if is_regional_indicator(first) {
            if let Some(next) = s[index..].chars().next() {
                if is_regional_indicator(next) {
                    index += next.len_utf8();
                }
            }
        } else if is_extend(first) || first == '\u{200D}' {
            // 开头的附加类字符自己组成一个 cluster。
            while let Some(next) = s[index..].chars().next() {
                if is_extend(next) || next == '\u{200D}' {
                    index += next.len_utf8();
                } else {
                    break;
                }
            }
        } else {
            // 基字符：吞掉后续 extend / ZWJ 序列。
            loop {
                let Some(next) = s[index..].chars().next() else {
                    break;
                };
                if is_extend(next) {
                    index += next.len_utf8();
                } else if next == '\u{200D}' {
                    index += next.len_utf8();
                    if let Some(after) = s[index..].chars().next() {
                        index += after.len_utf8();
                    }
                } else {
                    break;
                }
            }
        }

        clusters += 1;
        if clusters == n {
            return &s[..index];
        }
    }

    s
}
