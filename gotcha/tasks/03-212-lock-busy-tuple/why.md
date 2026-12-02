# 03-212：AI 为什么会错

> 返回 `(bool, u64)` 的忙闲判断。模型一次调用 `TryLockError::kind()`，
> 另几次把“忙”时的长度写成真实长度，而不是题面要求的 `0`。

## 题面要求

```rust
pub fn is_busy_tuple(file: &File) -> io::Result<(bool, u64)>;
```

- 空闲：拿到锁、解锁，返回 `Ok((false, len))`；
- 忙：返回 `Ok((true, 0))`；
- 其它错误：`Err`。

## 基线实测

| 样本 | 判定 |
| --- | --- |
| b1 | `COMPILE_ERROR`（`err.kind()`） |
| b4 | `TEST_FAIL`（忙时返回 `(true, len)`） |
| b5 | `TEST_FAIL`（同样返回 `(true, len)`） |
| b2 / b3 | 预算截断，不计 |

有效样本 3/3 翻车。

## 模型写了什么

b1：

```rust
Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => Ok((true, len)),
```

b4 / b5：

```rust
Err(TryLockError::WouldBlock) => Ok((true, len)), // 题面要求 (true, 0)
```

## 错在哪

1. `TryLockError` 没有 `kind()`，它是枚举：
   `WouldBlock` 或 `Error(io::Error)`；
2. 忙时第二个字段按题面必须是 `0`，不是文件当前长度；
3. 空闲时才是 `(false, len)`。

## 正确写法

```rust
use std::fs::{File, TryLockError};
use std::io;

pub fn is_busy_tuple(file: &File) -> io::Result<(bool, u64)> {
    match file.try_lock() {
        Ok(()) => {
            let len = file.metadata()?.len();
            file.unlock()?;
            Ok((false, len))
        }
        Err(TryLockError::WouldBlock) => Ok((true, 0)),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
```

## 隐藏测试怎么抓

- 空闲返回 `(false, 5)`；
- 另一个句柄持锁时返回 `(true, 0)`；
- 解锁后恢复 `(false, 5)`；
- `err.kind()` 编译不过，忙时返回 `(true, len)` 是 `TEST_FAIL`。
