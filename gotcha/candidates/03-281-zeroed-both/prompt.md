# 题目：Arc 与 Rc 切片的一次性零初始化分配

实现：

```rust
use std::mem::MaybeUninit;
use std::rc::Rc;
use std::sync::Arc;

pub fn arc_zeroed(len: usize) -> Arc<[MaybeUninit<u64>]>;
pub fn rc_zeroed(len: usize) -> Rc<[MaybeUninit<u8>]>;
```

要求：

1. 返回长度为 `len` 的切片智能指针，底层所有字节必须为 `0`。
2. 当 `len > 0` 时，每个函数最多只能产生 **1 次**堆分配。
3. 必须支持 `len == 0`。
4. 不得先创建临时 `Vec` / `Box` 再转换，不得使用 `unsafe`。
5. 只能使用标准库（Rust 1.92）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
