# 03-197：AI 为什么会错

> 按路径同时锁两个文件。模型把 `TryLockError` 当成 `io::Error`，调用不存在的 `.kind()`。

## 题面要求

```rust
pub fn try_lock_two_paths(a: &Path, b: &Path) -> io::Result<bool>;
```

- 两个都拿到排他锁：解锁两个，`Ok(true)`；
- `a` 被占用：`Ok(false)`；
- `b` 被占用：先释放 `a`，再 `Ok(false)`；
- 其它错误：`Err`，并尽量释放已经拿到的锁。

## 基线实测

| 样本 | 判定 |
| --- | --- |
| b1 | `COMPILE_ERROR` |
| b3 | `COMPILE_ERROR` |
| b5 | `PASS` |
| b2 / b4 | 预算截断，不计 |

有效样本 2/3 翻车。

## 模型写了什么

```rust
fn try_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(false),
        other => other,
    }
}
```

## 错在哪

`File::try_lock` 返回的是：

```rust
Result<(), std::fs::TryLockError>
```

`TryLockError` 是枚举，不是 `io::Error`：

```rust
pub enum TryLockError {
    WouldBlock,
    Error(io::Error),
}
```

所以：

- `e.kind()` 不存在；
- `other => other` 也不可能把 `Result<(), TryLockError>` 当
  `io::Result<bool>` 返回；
- 必须显式把 `WouldBlock` 映射成 `Ok(false)`，把 `Error(e)` 映射成 `Err(e)`。

## 正确写法

```rust
fn try_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
```

## 为什么模型会错

它记得“文件锁被占用通常看 `ErrorKind::WouldBlock`”，于是把
`TryLockError` 当成了 `io::Error`。这是旧经验（`fs2` / `flock`）和新标准库类型
之间的冲突，代码结构看起来完全合理，只有编译器的类型检查能抓住。

## 隐藏测试怎么抓

- 两个空闲文件返回 `true`；
- 第二个文件被另一个句柄占用时返回 `false`；
- 第二个失败后，第一个文件必须已经释放（用另一个句柄再试锁）；
- 直接对 `TryLockError` 调 `.kind()` 编译不过。
