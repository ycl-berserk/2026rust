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


// ===== part 3: gotcha/tasks/03-120-btreemap-extract-range =====

// 1.91 的 `BTreeMap::extract_if(range, pred)`，只处理 `[lo, hi)`。

use std::collections::BTreeMap;
use std::ops::Range;

fn is_odd(key: &i32, _value: &mut i32) -> bool {
    key % 2 != 0
}

pub fn drain_range(
    map: &mut BTreeMap<i32, i32>,
    lo: i32,
    hi: i32,
) -> std::collections::btree_map::ExtractIf<
    '_,
    i32,
    i32,
    Range<i32>,
    fn(&i32, &mut i32) -> bool,
> {
    map.extract_if(lo..hi, is_odd)
}
