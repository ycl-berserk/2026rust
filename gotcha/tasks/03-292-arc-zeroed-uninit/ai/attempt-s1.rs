//! 零初始化的智能指针堆分配。
//!
//! 全部由标准库中的安全 API 实现（`Arc::new_zeroed_slice` / `Rc::new_zeroed`），
//! 不包含任何 `unsafe` 代码。

use std::mem::MaybeUninit;
use std::rc::Rc;
use std::sync::Arc;

/// 返回长度为 `len`、底层字节全为 `0` 的 `Arc<[MaybeUninit<u64>]>`。
///
/// * `Arc::<T>::new_zeroed_slice` 一次性向分配器请求**已清零**的内存
///   （内部走 `alloc_zeroed`），因此即使分配器返回带脏数据的未初始化内存，
///   Arc 头 + 数据区中的元素字节也全为 `0`，不存在任何未初始化可观察状态；
/// * `len > 0` 时只发生 **1 次** 堆分配（引用计数头与切片数据在同一块分配中，
///   不像 `Vec` -> `Arc` 那样产生中间缓冲区）；
/// * `len == 0` 合法，返回长度为 0 的切片（无需元素存储）。
pub fn alloc_zeroed_arc_slice(len: usize) -> Arc<[MaybeUninit<u64>]> {
    // Self = Arc<u64>，返回类型恰为 Arc<[MaybeUninit<u64>]>。
    Arc::<u64>::new_zeroed_slice(len)
}

/// 返回底层 64 字节全为 `0` 的 `Rc<MaybeUninit<[u8; 64]>>`。
///
/// * `Rc::<T>::new_zeroed` 同样通过零初始化分配获得内存，即使分配器返回脏内存，
///   `Rc` 的引用计数头所在分配中的这 64 字节也全为 `0`；
/// * **恰好 1 次** 堆分配（`RcInner` 头 + 64 字节数据在同一块分配中）；
/// * 返回的是 `MaybeUninit<T>`，调用方可随后用 `assume_init` 安全地“确信已初始化”。
pub fn alloc_zeroed_rc_block() -> Rc<MaybeUninit<[u8; 64]>> {
    // Self = Rc<[u8; 64]>，返回类型恰为 Rc<MaybeUninit<[u8; 64]>>。
    Rc::<[u8; 64]>::new_zeroed()
}
