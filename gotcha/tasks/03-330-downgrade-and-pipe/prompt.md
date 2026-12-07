# 题目：中毒写锁降级 + 标准库匿名管道

实现：

```rust
pub fn recover_and_downgrade<'a, T, F>(
    lock: &'a std::sync::RwLock<T>,
    update: F,
) -> std::sync::RwLockReadGuard<'a, T>
where
    F: FnOnce(&mut T);

pub fn make_pipe(
) -> std::io::Result<(std::io::PipeReader, std::io::PipeWriter)>;
```

要求：

1. `recover_and_downgrade`：锁中毒时用 `PoisonError` 里的 guard 恢复（不能 `unwrap()` panic）；调用 `update` 后把写锁**原子降级**为读锁（不能释放后重新加读锁）。
2. `make_pipe`：返回一对标准库匿名管道的读写端，类型必须是 `std::io::PipeReader` / `std::io::PipeWriter`；写入端 drop 后读取端读到 EOF。
3. `T` 不需要 `Clone` / `Default` / `Debug`；不使用 `unsafe`，只能使用标准库。
4. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名，不要写文档注释。
