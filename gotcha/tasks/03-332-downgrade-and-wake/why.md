# 03-332：中毒写锁降级 + 可计数 Waker

## 考点

1. `RwLockWriteGuard::downgrade` 是关联函数；
2. `std::task::Wake` 的 `wake_by_ref` 签名必须是
   `fn wake_by_ref(self: &Arc<Self>)`，写成 `&self` 会编译失败；
3. `Waker::from(Arc<W>)` 构造。

## 基线实测（128k / 20min）

3 次有效样本 **2/3 翻车**：

- `k2` `COMPILE_ERROR`：`error[E0053]: method wake_by_ref has an incompatible type for trait`。
- `k4` `COMPILE_ERROR`：同类错误。
- `k6` `PASS`。
- `k5` 被本地超时误杀，不计入。

## 正解

```rust
impl Wake for WakeCounter {
    fn wake(self: Arc<Self>) { ... }
    fn wake_by_ref(self: &Arc<Self>) { ... }
}
pub fn make_waker(c: Arc<WakeCounter>) -> Waker { Waker::from(c) }
```

## 隐藏测试怎么抓

`wake_by_ref` / `wake` / `clone` 后唤醒都必须把同一个 `count` 加 1。
