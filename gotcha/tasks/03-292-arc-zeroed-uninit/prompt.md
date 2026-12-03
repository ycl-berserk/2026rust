# 零初始化智能指针堆分配（Arc::new_zeroed_slice / Rc::new_zeroed）

在 Rust 1.92 中用纯标准库实现以下函数（不得使用 `unsafe`）：

```rust
use std::mem::MaybeUninit;
use std::rc::Rc;
use std::sync::Arc;

pub fn alloc_zeroed_arc_slice(len: usize) -> Arc<[MaybeUninit<u64>]>;
pub fn alloc_zeroed_rc_block() -> Rc<MaybeUninit<[u8; 64]>>;
```

## 要求

1. `alloc_zeroed_arc_slice(len)` 返回长度为 `len` 的 `Arc<[MaybeUninit<u64>]>`，其底层所有元素的内存字节必须全为 `0`（即使系统未初始化分配器返回非零脏内存），且当 `len > 0` 时最多只能产生 **1 次**堆分配。
2. `alloc_zeroed_rc_block()` 返回 `Rc<MaybeUninit<[u8; 64]>>`，其底层 64 字节必须全为 `0`，且恰好只能产生 **1 次**堆分配。
3. 必须支持 `len == 0`。

只输出 `lib.rs`，只使用标准库，不得使用 `unsafe`。
