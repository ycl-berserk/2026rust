# 线程内临时分发器

在 Rust 1.91 实现以下接口：

    pub fn current(fallback: u32) -> u32;
    pub fn with_dispatcher<T>(id: u32, run: impl FnOnce() -> T) -> T;

`current` 返回当前线程最内层的临时分发器 ID。没有临时分发器时，返回本次调用的 `fallback`。任何 `u32` 都是有效 ID，包括 `0`。

`with_dispatcher` 在当前线程设置临时 ID，然后调用 `run` 一次，原样返回它的返回值。`run` 可以再次调用这两个函数。内部调用结束后恢复外层 ID，最外层结束后恢复无覆盖状态。

如果 `run` panic，必须在栈展开时恢复调用前的状态，并让同一个 panic 继续传播。一个线程的覆盖不能影响其他线程，包括在覆盖期间新创建的线程。

只输出 `lib.rs`。只使用标准库，不得使用 `unsafe`。回调和返回值允许借用调用方数据，不要求实现 `Send`、`Clone` 或 `'static`。
