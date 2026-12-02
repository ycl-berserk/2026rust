# 03-204：AI 为什么会错

> 判断文件是否被锁。模型把 `try_lock` 当成返回 `bool`。

## 题面要求

```rust
pub fn is_busy(file: &File) -> io::Result<bool>;
```

- 锁被挡住：`Ok(true)`；
- 拿到锁：立即解锁，`Ok(false)`；
- 其它错误：`Err`。

## 基线实测

| 样本 | 判定 |
| --- | --- |
| b1 | `COMPILE_ERROR` |
| b3 | `COMPILE_ERROR` |
| b5 | `COMPILE_ERROR` |
| b2 / b4 | 预算截断，不计 |

有效样本 3/3 翻车。

## 模型写了什么

```rust
pub fn is_busy(file: &File) -> io::Result<bool> {
    if file.try_lock()? {
        file.unlock()?;
        Ok(false)
    } else {
        Ok(true)
    }
}
```

还有一版：

```rust
match file.try_lock()? {
    Ok(()) => { ... }
    Err(TryLockError::WouldBlock) => Ok(true),
    ...
}
```

## 错在哪

`try_lock` 返回 `Result<(), TryLockError>`：

1. `file.try_lock()?` 在 `io::Result` 函数里成功值是 `()`，不是 `bool`；
2. `if ()` 编译失败；
3. `match file.try_lock()?` 是对 `()` 做 match，不是对 `Result` 做 match；
4. 正确做法是直接 `match file.try_lock()`，不要先 `?`。

## 正确写法

```rust
use std::fs::{File, TryLockError};
use std::io;

pub fn is_busy(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok(false)
        }
        Err(TryLockError::WouldBlock) => Ok(true),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
```

## 为什么模型会错

题面“忙不忙”太像布尔函数，模型直接把 `try_lock` 当 `bool`。
它没有意识到标准库用的是 `Result<(), TryLockError>`，`?` 只会把错误提前返回，
不会把成功值变成 `true`。

## 隐藏测试怎么抓

- 空闲文件返回 `false`；
- 另一个句柄持锁时返回 `true`；
- 解锁后恢复 `false`；
- `if file.try_lock()?` 和 `match file.try_lock()?` 都编译不过。
