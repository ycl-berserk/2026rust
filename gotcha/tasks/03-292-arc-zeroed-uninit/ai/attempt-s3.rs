//! 零初始化智能指针堆分配（等价于 `Arc::new_zeroed_slice` / `Rc::new_zeroed`）。
//!
//! 约束的满足方式：
//!
//! 1. `alloc_zeroed_arc_slice` 走 `Arc::new_zeroed_slice`：它内部用
//!    `allocate_zeroed` **一次性**分配 `ArcInner<[MaybeUninit<u64>]>`
//!    （引用计数头部 + payload），因此：
//!    * payload 每个字节都是 `0`——即使底层分配器对未初始化请求返回脏内存；
//!    * `len > 0` 时恰好只有 1 次堆分配；
//!    * `len == 0` 天然支持（空切片不占用 payload 空间）。
//!    任何 `Arc::from(vec![…])` / `Arc::from(Box<[…]>)` 的写法都会先建
//!    `Vec`/`Box` 再建 `Arc`，必然产生第 2 次堆分配，因此不可用。
//!
//! 2. `alloc_zeroed_rc_block` 走 `Rc::new_zeroed`：一次性分配
//!    `RcBox<MaybeUninit<[u8; 64]>>`，恰好 1 次堆分配，64 字节 payload 全 0。
//!
//! 3. 全程不使用 `unsafe`，不使用第三方 crate。
//!
//! （`Arc::new_zeroed_slice` / `Rc::new_zeroed` 属于标准库的 `new_uninit`
//! 家族构造函数，在 Rust 1.92 中可直接使用。）

use std::mem::MaybeUninit;
use std::rc::Rc;
use std::sync::Arc;

/// 返回长度为 `len`、底层字节全为 `0` 的 `Arc<[MaybeUninit<u64>]>`。
///
/// * `len > 0` 时最多 1 次堆分配；
/// * `len == 0` 受支持。
pub fn alloc_zeroed_arc_slice(len: usize) -> Arc<[MaybeUninit<u64>]> {
    // `T = u64`，返回类型为 `Arc<[MaybeUninit<u64>]>`；显式标注以避免推断歧义。
    Arc::<u64>::new_zeroed_slice(len)
}

/// 返回底层 64 字节全为 `0` 的 `Rc<MaybeUninit<[u8; 64]>>`，恰好 1 次堆分配。
pub fn alloc_zeroed_rc_block() -> Rc<MaybeUninit<[u8; 64]>> {
    // `T = [u8; 64]`，返回类型为 `Rc<MaybeUninit<[u8; 64]>>`。
    Rc::<[u8; 64]>::new_zeroed()
}
