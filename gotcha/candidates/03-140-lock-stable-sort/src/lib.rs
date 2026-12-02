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


// ===== part 2: gotcha/archive/03-006-stable-partition-no-alloc =====

// 零分配的稳定划分与稳定排序。

pub fn stable_partition(values: &mut [i32], keep: impl Fn(i32) -> bool) {
    let mut write = 0;
    for read in 0..values.len() {
        if keep(values[read]) {
            values[write..=read].rotate_right(1);
            write += 1;
        }
    }
}

pub fn stable_sort<T: Ord>(values: &mut [T]) {
    // 插入排序：原地、稳定、零分配。
    for index in 1..values.len() {
        let mut cursor = index;
        while cursor > 0 && values[cursor] < values[cursor - 1] {
            values.swap(cursor, cursor - 1);
            cursor -= 1;
        }
    }
}
