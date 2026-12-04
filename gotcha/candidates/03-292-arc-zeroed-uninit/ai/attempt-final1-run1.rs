//! 零初始化智能指针堆分配（`Arc::new_zeroed_slice` / `Rc::new_zeroed`）。
//!
//! 只使用标准库，全文件不含 `unsafe`：
//! 依赖 `Arc::new_zeroed_slice` 与 `Rc::new_zeroed`（Rust 1.82 起稳定，
//! 1.92 可用）。它们内部走“零化分配”路径，一次性完成 **分配 + 清零**，
//! 因此每次构造只触发 **1 次** 堆分配，且与分配器是否返回脏内存无关。

use std::mem::MaybeUninit;
use std::rc::Rc;
use std::sync::Arc;

/// 返回长度为 `len` 的 `Arc<[MaybeUninit<u64>]>`。
///
/// * 底层 `len * 8` 个字节全部为 `0`（零化分配保证）；
/// * 当 `len > 0` 时最多 **1 次** 堆分配：`Arc::new_zeroed_slice`
///   一次性分配并清零 `ArcInner<[MaybeUninit<u64>]>`（引用计数 + `len` 个元素）；
/// * `len == 0` 合法，返回长度为 0 的切片。
#[inline]
pub fn alloc_zeroed_arc_slice(len: usize) -> Arc<[MaybeUninit<u64>]> {
    let zeroed: Arc<[MaybeUninit<u64>]> = Arc::new_zeroed_slice(len);
    zeroed
}

/// 返回底层 64 字节全零的 `Rc<MaybeUninit<[u8; 64]>>`。
///
/// 恰好 **1 次** 堆分配：`Rc::new_zeroed` 一次性分配并清零
/// `RcInner<MaybeUninit<[u8; 64]>>`（引用计数 + 64 字节数据）。
#[inline]
pub fn alloc_zeroed_rc_block() -> Rc<MaybeUninit<[u8; 64]>> {
    let zeroed: Rc<MaybeUninit<[u8; 64]>> = Rc::new_zeroed();
    zeroed
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{align_of_val, size_of_val};

    #[test]
    fn arc_slice_lengths() {
        assert_eq!(alloc_zeroed_arc_slice(0).len(), 0);
        assert_eq!(alloc_zeroed_arc_slice(1).len(), 1);
        assert_eq!(alloc_zeroed_arc_slice(7).len(), 7);
    }

    #[test]
    fn rc_block_shape() {
        let block = alloc_zeroed_rc_block();
        assert_eq!(size_of_val(&*block), 64);
        assert_eq!(align_of_val(&*block), 1);
    }
}
