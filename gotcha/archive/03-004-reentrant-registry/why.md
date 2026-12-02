# 03-004：AI 为什么会错

## 题面要求

`Registry` 必须 `Send + Sync`，可被 `Arc` 共享；回调里可以继续 `subscribe` /
`unsubscribe` / `emit`，不得 panic、不得死锁；多线程可以同时 `emit`。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
use std::cell::RefCell;
use std::rc::Rc;

pub struct Registry {
    callbacks: RefCell<Vec<(i32, usize, Rc<Box<dyn Fn(u32)>>)>>,
}

pub fn emit(&self, value: u32) {
    for (_, _, callback) in self.callbacks.borrow().iter() {   // ← 一直持有借用
        callback(value);
    }
}
```

两个致命问题：

1. `Rc` / `RefCell` 不是 `Send` / `Sync`，隐藏测试第一行
   `assert_send_sync::<Registry>()` 直接编译失败：
   `Rc<RefCell<...>> cannot be sent between threads safely`。
2. 即使不要求线程安全，`emit` 在 `borrow()` 期间调用回调；回调里再 `subscribe`
   会 `borrow_mut()`，触发 `RefCell` 的 “already borrowed: BorrowMutError” panic。

如果换成 `Mutex` 但**持锁调用回调**，回调里再 `subscribe` / `emit` 会死锁，
隐藏测试会以 `TIMEOUT` 结束。

## 踩到的 Rust 概念

1. **`Send` / `Sync` 是编译期属性**：`Rc` 的引用计数不是原子的，`RefCell` 不是同步的；
   跨线程共享要用 `Arc` + `Mutex` / `RwLock`。
2. **锁的作用域**：`emit` 只能在持锁时做“快照”，回调必须在锁外调用，
   否则重入会死锁。
3. **`RefCell` 的运行时借用检查**：`borrow()` 未释放时 `borrow_mut()` 会 panic，
   不是编译错误。
4. **快照语义**：先把 `Arc<dyn Fn>` 克隆到一个 `Vec`，再排序、再调用；
   回调中的增删只影响下一次 `emit`。

## 正确思路

```rust
let mut snapshot = {
    let entries = lock_or_recover(&self.entries);
    entries.iter().map(|e| (e.priority, e.id, Arc::clone(&e.callback))).collect()
};
snapshot.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
for (_, _, callback) in snapshot {
    callback(value);        // 锁已经释放
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补
