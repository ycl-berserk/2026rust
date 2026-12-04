# 03-177：AI 为什么会错

> 排他锁 + 清空文件。模型不仅搞错了 `try_lock` 的返回类型，还编了一个
> 不存在的 `std::fs::TryLockResult`。

## 题面要求

```rust
pub fn try_truncate(file: &File) -> io::Result<bool>;
```

- 拿到排他锁：`set_len(0)`，解锁，`Ok(true)`；
- 锁被占用：不修改文件，`Ok(false)`；
- 其它错误：`Err`。

## 基线实测

| 样本 | 判定 |
| --- | --- |
| b1 | `COMPILE_ERROR` |
| b2 | `COMPILE_ERROR` |
| b3 | `COMPILE_ERROR` |

模型写的是：

```rust
match file.try_lock()? {
    std::fs::TryLockResult::WouldBlock => Ok(false),
    std::fs::TryLockResult::Ok => { ... }
}
```

## 错在哪

1. **没有 `std::fs::TryLockResult` 这个类型**。标准库是
   `Result<(), std::fs::TryLockError>`，`TryLockError` 才是枚举。
2. `?` 会把 `TryLockError` 通过 `From<TryLockError> for io::Error` 转成
   `io::Error`，成功值是 `()`；拿 `()` 去 match `TryLockResult` 更不可能。
3. 正确的错误分支是 `TryLockError::WouldBlock` 和 `TryLockError::Error(e)`。

## 正确写法

```rust
use std::fs::{File, TryLockError};
use std::io;

pub fn try_truncate(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.set_len(0)?;
            file.unlock()?;
            Ok(true)
        }
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
```

## 为什么模型会错

`File::try_lock` 在 1.89 才稳定；模型对它的返回类型没有可靠记忆，
于是把“try + Result”拼成了一个看起来合理的 `TryLockResult`。
这类“编造标准库类型”的错误，比单纯忘记 API 更难自查，因为代码结构看起来完全正常。

## 隐藏测试怎么抓

- 空闲时文件被清空且返回 `Ok(true)`；
- 另一个句柄持锁时返回 `Ok(false)`，文件内容不变；
- 解锁后再调用能成功清空；
- 直接写 `TryLockResult` / `io::Result<bool>` 都会在编译期失败。
