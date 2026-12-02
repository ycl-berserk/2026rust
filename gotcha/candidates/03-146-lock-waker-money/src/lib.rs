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


// ===== part 3: gotcha/archive/03-002-money-display-flags =====

// 金额 Display：手写元/分，并把 width/fill/align/sign 交给 `Formatter`。

use std::fmt;

pub struct Money {
    cents: i64,
}

impl Money {
    pub fn new(cents: i64) -> Money {
        Money { cents }
    }

    pub fn cents(&self) -> i64 {
        self.cents
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // i64::MIN 的绝对值放不进 i64，用 unsigned_abs 避免溢出。
        let magnitude = self.cents.unsigned_abs();
        let whole = group_digits(magnitude / 100);
        let fraction = magnitude % 100;

        let sign = if self.cents < 0 {
            "-"
        } else if f.sign_plus() {
            "+"
        } else {
            ""
        };
        let text = format!("{sign}{whole}.{fraction:02}");

        // `{:08}`：sign_aware_zero_pad 为真且没有显式 align，零要补在符号之后。
        if f.sign_aware_zero_pad() && f.align().is_none() {
            if let Some(width) = f.width() {
                let current = text.chars().count();
                if width > current {
                    let padding = width - current;
                    let (sign, rest) = match text.chars().next() {
                        Some('-') | Some('+') => text.split_at(1),
                        _ => ("", text.as_str()),
                    };
                    let padded = format!("{sign}{}{rest}", "0".repeat(padding));
                    return f.pad(&padded);
                }
            }
        }

        f.pad(&text)
    }
}

fn group_digits(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}
