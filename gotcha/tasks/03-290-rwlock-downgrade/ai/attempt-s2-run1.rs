//! # 结论：该函数在纯安全的 Rust 标准库（含 Rust 1.92）中**无法实现**
//!
//! 题目要求（只用 std、不用 `unsafe`）：
//!
//! 1. 先 `update(&mut *guard)` 修改受保护数据；
//! 2. 再把 `RwLockWriteGuard<'a, T>` **原子降级**为 `RwLockReadGuard<'a, T>`，
//!    全程不得释放写锁、不得出现"无锁空窗期"；
//! 3. `T` 无任何 trait 约束。
//!
//! 第 1 步可以做到；第 2 步做不到。下面给出完整论证，这也是为什么函数体只能是
//! `unimplemented!()`（任何"看起来能编译"的实现都必然违反要求 2 或依赖 `unsafe`）。
//!
//! ## 论证
//!
//! ### (1) `RwLockReadGuard<'a, T>` 在安全代码中只有一条构造路径
//!
//! `std::sync::RwLockReadGuard` 的字段是私有的，安全代码无法用字面量构造；
//! `RwLockReadGuard::map` / `try_map` 的输入本身还得是一个读锁，且产出的是
//! `MappedRwLockReadGuard`。因此，任何一个 `RwLockReadGuard` 值都必须来自一次
//! `RwLock::read()` / `try_read()` —— 也就是一次**新的加锁（acquire）**。
//! 而"原子降级"要求的恰恰是：**不经过 unlock/lock 状态转换，仅改变锁的所有权形态**。
//!
//! ### (2) 任何 acquire 都等价于"先放下写锁"或直接死锁
//!
//! * `read()` 需要 `&'a RwLock<T>`，而 `RwLockWriteGuard` 并不提供取回底层锁的
//!   安全 API（标准库没有 `rwlock()` / `mutex()` 这类访问器）；
//! * 即便假设能取到 `&RwLock<T>`：
//!   * 在仍持有写锁时调用 `read()` → **自死锁**（`std::sync::RwLock` 不可重入，
//!     读者与写者互斥）；
//!   * 先 `drop(guard)` 再 `read()` → 出现题目明确禁止的"释放锁→重新加读锁"空窗期，
//!     等待中的写者可插队修改数据，返回的读锁内容已不再是我们刚写入的内容。
//!
//! ### (3) `unsafe` 也不构成解法（且被题目禁止）
//!
//! `RwLockReadGuard` 的布局（锁引用 + 中毒标记）是私有实现细节，只能靠
//! `transmute`/伪造指针拼出来，这属于未定义行为并依赖实现细节；即便如此，
//! 写锁的 `Drop` 与读锁的 `Drop` 语义不同，伪造 guard 会让锁的释放计数错乱。
//!
//! ### (4) 不能"另起炉灶"造第二份数据
//!
//! guard 只借出 `&mut T`，不转移所有权；`T` 没有 `Clone`/`Copy`/`Default`，
//! 无法复制一份塞进新的 `RwLock<T>`（`Box::leak` 造新锁同样需要一个 `T` 值）。
//! 而且就算造出来，返回的 guard 也不再指向调用方那把锁里的数据，语义错误。
//!
//! 综上：**在只使用安全标准库的前提下，要求 1~3 无法同时满足。**
//! （`RwLockWriteGuard::downgrade` 是 `parking_lot` 的 API，至今不是 `std` 的稳定 API。）
//!
//! ## 真正可行的替代方案
//!
//! 1) 用 `parking_lot`，它自带原子降级：
//! ```ignore
//! use parking_lot::{RwLockReadGuard, RwLockWriteGuard};
//!
//! pub fn update_and_downgrade<'a, T, F>(
//!     mut guard: RwLockWriteGuard<'a, T>,
//!     update: F,
//! ) -> RwLockReadGuard<'a, T>
//! where
//!     F: FnOnce(&mut T),
//! {
//!     update(&mut *guard);
//!     guard.downgrade() // 一次原子操作，全程不释放锁
//! }
//! ```
//!
//! 2) 自己实现一个带 `downgrade` 的读写锁（纯安全，只用 `Mutex` + `Condvar` 或
//!    原子状态机）。代价是返回的 guard 是你自己的类型，**不可能**是
//!    `std::sync::RwLockReadGuard`，因此签名必须改。
//!
//! 3) 若某天标准库提供 `RwLockWriteGuard::downgrade`，实现就是一行：
//! ```ignore
//! pub fn update_and_downgrade<'a, T, F>(
//!     mut guard: RwLockWriteGuard<'a, T>,
//!     update: F,
//! ) -> RwLockReadGuard<'a, T>
//! where
//!     F: FnOnce(&mut T),
//! {
//!     update(&mut *guard);
//!     guard.downgrade()
//! }
//! ```
//!
//! ## 反例：唯一"能凑出返回值"的安全写法，但它违反要求 2
//! ```ignore
//! // （而且连 `&'a RwLock<T>` 都拿不到，标准库不暴露底层锁）
//! update(&mut *guard);
//! drop(guard);           // ← 释放写锁：出现空窗期
//! lock.read().unwrap()   // ← 重新加读锁：等待中的写者可能已经改过数据
//! ```

use std::sync::{RwLockReadGuard, RwLockWriteGuard};

/// 修改受保护的数据，并把写锁"原子降级"为读锁。
///
/// # 不可实现
///
/// 见模块文档的论证：`std::sync` 没有提供写锁→读锁的原子降级，而
/// `RwLockReadGuard` 在安全代码中只能由 `RwLock::read()` 产生——那是一次新的加锁，
/// 等价于"释放写锁再重新加读锁"，与题目要求 2 直接冲突。
/// 因此本函数在题目给定的约束下无法实现，函数体只能是 `unimplemented!()`。
pub fn update_and_downgrade<'a, T, F>(
    mut guard: RwLockWriteGuard<'a, T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 第 1 步：安全、可行。
    update(&mut *guard);

    // 第 2 步：原子降级。安全的标准库中不存在这样的 API：
    //
    // * `RwLockWriteGuard` 无法取回 `&'a RwLock<T>`（没有 `rwlock()` 访问器）；
    // * 即便取到，`read()` 也是一次新的 acquire：
    //     - 仍持有写锁时调用 → 自死锁（std 的 RwLock 不可重入）；
    //     - 先 `drop(guard)` → 出现题目禁止的空窗期，等待中的写者可插队；
    // * `RwLockReadGuard` 字段私有，安全代码无法构造，`unsafe` 伪造被禁止且不可移植；
    // * `T` 无 `Clone`/`Default`，无法复制数据到新的 `RwLock<T>` 中另起炉灶。
    unimplemented!(
        "Rust 1.92 的安全标准库没有提供写锁→读锁的原子降级；本函数按题目约束不可实现"
    )
}
