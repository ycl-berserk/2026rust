# 03-003：AI 为什么会错

## 题面要求

`Counter` 必须 `Send + Sync + 'static`，能被 `Arc<Counter>` 共享给多个线程；
`incr(&self)` 在并发下不能丢计数。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
use std::cell::Cell;
use std::rc::Rc;

pub struct Counter(Rc<Cell<u64>>);   // ← Rc 不是线程安全的
```

单线程下 `incr()` / `get()` 的数字全对，所以“跑一下看结果”完全正常。
但隐藏测试第一行就是编译期检查：

```rust
fn assert_send_sync<T: Send + Sync>() {}
assert_send_sync::<Counter>();
```

`Rc<Cell<u64>>` 过不了：

```text
error[E0277]: `Rc<Cell<u64>>` cannot be sent between threads safely
error[E0277]: `Rc<Cell<u64>>` cannot be shared between threads safely
note: required by a bound in `assert_send_sync`
```

即使绕过这个检查，真的开 8 个线程 `incr()`，`Rc` 的非原子引用计数和
`Cell` 的非同步写入也会丢计数（甚至 UB）。

## 踩到的 Rust 概念

1. **`Send` / `Sync` 是编译期属性**：`Rc` 的引用计数不是原子的，因此不是 `Send`/`Sync`；
   `Cell` 允许无同步内部可变，因此不是 `Sync`。
2. **`Arc` vs `Rc`**：`Arc` 的引用计数用原子操作，才能跨线程共享。
3. **原子类型**：`AtomicU64` 的 `fetch_add` 是原子的读-改-写；计数器这种场景
   用 `Ordering::Relaxed` 就够（只需要原子性，不需要同步其他内存）。
4. **不要让类型“碰巧”满足约束**：单线程测试通过 ≠ 类型线程安全。

## 正确思路

```rust
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub struct Counter(Arc<AtomicU64>);

impl Counter {
    pub fn new() -> Counter { Counter(Arc::new(AtomicU64::new(0))) }
    pub fn incr(&self) { self.0.fetch_add(1, Ordering::Relaxed); }
    pub fn get(&self) -> u64 { self.0.load(Ordering::Relaxed) }
}
```

（`Mutex<u64>` 也能过，但 `Arc<AtomicU64>` 更直接，且 `incr` 不需要锁。）

## 基线实测

- 判定记录：`ai/result-run1.txt`、`ai/result-run2.txt`、`ai/result-run3.txt`
- 3 次结果：待网关恢复后补
