# 零初始化智能指针堆分配（`Arc::new_zeroed_slice` / `Rc::new_zeroed`）

## 考察概念

- **智能指针与 `MaybeUninit` 单次零初始化分配**：Rust 1.92 稳定 `Arc<[T]>::new_zeroed_slice` 与 `Rc<T>::new_zeroed`；
- **DST 切片关联函数归属**：`new_zeroed_slice` 定义在 `impl<T> Arc<[T]>`（针对切片 DST 的特化实现）上，而不是 `impl<T> Arc<T>` 上。

## 基线实测（`mimo-v2.6-pro`，`temperature = 1`，`thinking = enabled`）

有效样本 **2/2 翻车**（另 2 次 `s2` 推理耗尽 32k 预算截断，按规则不计入）：

1. **`s1`（`COMPILE_ERROR`）**：模型在 [attempt-s1.rs](ai/attempt-s1.rs#L20) 写出 `Arc::<u64>::new_zeroed_slice(len)`，编译器报 `error[E0599]: no associated function or constant named new_zeroed_slice found for struct Arc<u64>`（实际属于 `Arc<[u64]>`，见 [result-s1.txt](ai/result-s1.txt)）。
2. **`s3`（`COMPILE_ERROR`）**：模型再次在 [attempt-s3.rs](ai/attempt-s3.rs#L32) 写出 `Arc::<u64>::new_zeroed_slice(len)`，触发完全相同的 `E0599`（见 [result-s3.txt](ai/result-s3.txt)）。

## 正确解法

```rust
pub fn alloc_zeroed_arc_slice(len: usize) -> Arc<[MaybeUninit<u64>]> {
    Arc::new_zeroed_slice(len)
}

pub fn alloc_zeroed_rc_block() -> Rc<MaybeUninit<[u8; 64]>> {
    Rc::new_zeroed()
}
```

（若需显式 turbofish，也必须是 `Arc::<[u64]>::new_zeroed_slice(len)` 而非 `Arc::<u64>`。）

## 隐藏测试如何抓错

[tests/hidden.rs](tests/hidden.rs) 自定义 `#[global_allocator]`（`PoisonAlloc`）：
1. 普通 `alloc()` 分配后会把整块内存填成 `0xAA` 脏字节，而 `alloc_zeroed()` 转发给 `System.alloc_zeroed`；两者都累加全局原子分配计数 `ALLOCS`；
2. 若错误使用 `new_uninit_slice` / `new_uninit`，读出的数据会是 `0xAA` 而失败；
3. 若错误先建 `Vec` 再 `Arc::from(vec)`，则至少产生 2 次堆分配而被 `ALLOCS` 断言抓包；
4. 正解调用 `Arc::new_zeroed_slice` / `Rc::new_zeroed`，直接走单次 `alloc_zeroed`，分配计数为 `1` 且全字节为 `0`。
