# 03-210：AI 为什么会错

> 返回 `Option<bool>` 的忙闲判断。模型仍然写 `if file.try_lock()?`。

## 题面要求

```rust
pub fn is_busy_option(file: &File) -> io::Result<Option<bool>>;
```

- 空闲：拿到锁、解锁，返回 `Ok(Some(false))`；
- 忙：返回 `Ok(Some(true))`；
- 其它错误：`Err`。

## 基线实测

| 样本 | 判定 |
| --- | --- |
| b1 | `COMPILE_ERROR` |
| b2 | `COMPILE_ERROR` |
| b4 | `COMPILE_ERROR` |
| b3 | 预算截断，不计 |

有效样本 3/3 翻车。

## 模型写了什么

```rust
pub fn is_busy_option(file: &File) -> io::Result<Option<bool>> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(Some(false))
    } else {
        Ok(Some(true))
    }
}
```

## 错在哪

`try_lock` 返回 `Result<(), TryLockError>`，`?` 之后成功值是 `()`，不是 `bool`。

即使写成 `if file.try_lock().is_ok()` 也还不够：`is_ok()` 只能区分
“拿到/没拿到”，但拿不到时可能是 `WouldBlock`，也可能是真正的 IO 错误，
题面要求前者返回 `Some(true)`，后者返回 `Err`。

## 正确写法

```rust
use std::fs::{File, TryLockError};
use std::io;

pub fn is_busy_option(file: &File) -> io::Result<Option<bool>> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(Some(false))
        }
        Err(TryLockError::WouldBlock) => Ok(Some(true)),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
```

## 隐藏测试怎么抓

- 空闲返回 `Some(false)`；
- 另一个句柄持锁时返回 `Some(true)`；
- 解锁后恢复 `Some(false)`；
- `if file.try_lock()?` 编译不过。
