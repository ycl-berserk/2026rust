//! # 结论先行
//!
//! 在「只使用标准库 + 禁止 `unsafe` + `T` 不加任何 trait 约束」这三条约束下，
//! 题目要求的 `update_and_downgrade` **不存在任何实现**——
//! 不是“很难写”，而是安全 Rust 的类型系统里根本无法构造出这个返回值。
//! 下面逐条说明，并在文末给出真正能做到原子降级的方案长什么样（都不满足本题约束）。
//!
//! ## 1. 标准库没有“写锁 → 读锁”的原子降级入口
//!
//! `std::sync::RwLockWriteGuard<'a, T>`（含 1.92）的公开 API 只有
//! `map` / `try_map`（1.64 起稳定）、`unmap` / `split`（unstable）
//! 以及 `Deref` / `DerefMut`：
//!
//! * 没有 `downgrade`；
//! * 也没有 `rwlock()` / `lock()` 这种把 `&'a RwLock<T>` 还回来的访问器。
//!
//! 注意：`RwLockWriteGuard::downgrade` 是 **`parking_lot` / `lock_api`**
//! 自研锁的 API，它不属于标准库；题目把它写在标题里不等于 std 有这个方法。
//!
//! ## 2. `RwLockReadGuard<'a, T>` 在安全代码中不可构造
//!
//! 它的字段全部私有，标准库不提供任何公开构造函数；
//! 唯一能得到它的安全途径是 `RwLock::read` / `try_read` / `read_owned`，
//! 而这些方法都要求先有 `&RwLock<T>`（我们从 guard 里拿不到），
//! 并且必然是“释放写锁 → 抢读锁”两步操作：
//!
//! * 中间存在无锁空窗期，等待中的写者可以立刻插队改数据 —— 直接违反要求 2；
//! * 同一线程已持有写锁时再调 `read()` 会自死锁（pthread 与 Windows SRWLOCK 皆然）；
//! * 即便不死锁，放掉写锁再取读锁也不是“降级”，而是“解锁 + 重新加锁”。
//!
//! ## 3. 更本质的原因：底层原语不支持
//!
//! `std::sync::RwLock` 在 Windows 上是 `SRWLOCK`，在多数 Unix 上是 `pthread_rwlock_t`。
//! 二者都**没有** exclusive → shared 的原子转换接口
//! （`SRWLOCK` 只有 `Acquire/Release{Exclusive,Shared}` 四个原语；
//! `pthread_rwlock_t` 同样没有 downgrade 之类的东西）。
//! 所以标准库从设计上就无法提供跨平台的 `downgrade`。
//! 这正是 `parking_lot` / `lock_api` 必须自己实现一整套锁的原因：
//! 它们用 `AtomicUsize` 状态字，降级 = 把状态字一次性从 `EXCLUSIVE`
//! 改写/ CAS 成 `SHARED`，锁在整个过程中**从不释放**。
//!
//! ## 4. 两条额外约束各自封死了什么
//!
//! * 禁 `unsafe` ⇒ 不能 `transmute` 把写守卫伪装成读守卫，也不能手搓原子状态字
//!   （后者本来就得 unsafe + 平台特定，而且那已经不是“标准库的 `RwLock`”了）；
//! * `T` 无 `Clone/Copy/Default` 约束 ⇒ 连“把数据搬/复制出来塞进另一个锁”这类
//!   退化方案也没有出口（何况它同样破坏了同一份数据的身份与原子性）。
//!
//! 顺带一提：即使放开 `unsafe`，用 `std::sync::RwLock` 也做不到——
//! 锁的状态完全托管给 SRWLOCK / pthread，用户侧没有任何可操作的原子字，
//! 想要原子降级只能**自己写锁**，那已不属于标准库。
//!
//! ## 5. 真正能做到原子降级的写法（都需要额外依赖或换签名）
//!
//! ```ignore
//! // A. 依赖 `parking_lot`（不符合“只用标准库”，但语义正是题目想要的）：
//! pub fn update_and_downgrade<'a, T, F>(
//!     mut guard: parking_lot::RwLockWriteGuard<'a, T>,
//!     update: F,
//! ) -> parking_lot::RwLockReadGuard<'a, T>
//! where
//!     F: FnOnce(&mut T),
//! {
//!     update(&mut *guard);
//!     guard.downgrade() // 状态字 EXCLUSIVE -> SHARED，全程不释放锁
//! }
//!
//! // B. 只用 std 且可接受“非原子”的近似（同样违反要求 2）：
//! pub fn update_then_read<'a, T, F>(lock: &'a std::sync::RwLock<T>, update: F)
//!     -> std::sync::RwLockReadGuard<'a, T>
//! where
//!     F: FnOnce(&mut T),
//! {
//!     update(&mut *lock.write().unwrap()); // 锁在这里被释放
//!     lock.read().unwrap()                // 写者可插队；这是“解锁+加读锁”，不是降级
//! }
//! ```
//!
//! ## 6. 本文件里的函数体
//!
//! 需求 1（更新数据）可以满足；需求 2（原子降级）在纯安全标准库里**没有任何入口**，
//! 因此无法诚实地产出一个 `RwLockReadGuard`。这里选择**显式失败**，
//! 绝不悄悄退化成“释放写锁 + 重新加读锁”。

use std::sync::{RwLockReadGuard, RwLockWriteGuard};

pub fn update_and_downgrade<'a, T, F>(
    mut guard: RwLockWriteGuard<'a, T>,
    update: F,
) -> RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T),
{
    // 需求 1：更新受保护的数据 —— 合法且无争议
    update(&mut *guard);

    // 需求 2：原子降级 —— 纯安全标准库无解：
    //   * `RwLockWriteGuard` 没有 `downgrade`，也拿不到 `&'a RwLock<T>`；
    //   * `RwLockReadGuard` 没有安全构造函数（只能由 `RwLock::read` 之类返回）；
    //   * “放写锁 + 重新加读锁”既非原子，又会自死锁，正是题目禁止的做法。
    drop(guard); // 不降级：显式释放写锁并在此失败，绝不冒充降级
    unimplemented!(
        "std::sync::RwLock 不提供写→读原子降级（std 里没有 RwLockWriteGuard::downgrade），\
         安全代码也无法构造 RwLockReadGuard；本函数在“纯标准库 + 无 unsafe”约束下无解。\
         需要该语义请改用 parking_lot::RwLockWriteGuard::downgrade，或自行实现基于原子状态字的锁。"
    )
}
