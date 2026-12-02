# 03-211：AI 为什么会错

> 返回 `"free"` / `"busy"` 字符串。模型一次把语义写反，一次把 `try_lock` 当 `bool`。

## 题面要求

```rust
pub fn is_busy_str(file: &File) -> io::Result<&'static str>;
```

- 拿到排他锁：立即解锁，返回 `"free"`；
- 锁被挡住：返回 `"busy"`；
- 其它错误：`Err`。

## 基线实测

| 样本 | 判定 |
| --- | --- |
| b1 | `TEST_FAIL` |
| b2 | `COMPILE_ERROR` |
| b3 | 预算截断，不计 |

有效样本 2/3 翻车。

## 模型写了什么

b1 把字符串写反了：

```rust
match file.try_lock() {
    Ok(()) => {
        file.unlock()?;
        Ok("忙")      // 应该是 "free"
    }
    Err(TryLockError::WouldBlock) => Ok("闲"), // 应该是 "busy"
    ...
}
```

b2 又退化成：

```rust
match file.try_lock() {
    Ok(true) => { ... }
    Ok(false) => Ok("忙"),
    Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok("闲"),
    ...
}
```

## 错在哪

1. `try_lock` 成功值是 `()`，不是 `true`；
2. `TryLockError` 没有 `kind()`；
3. 语义上 `Ok(())` 表示“拿到了锁”，也就是“空闲”，应该返回 `"free"`；
   `WouldBlock` 才是“忙”。

## 正确写法

```rust
use std::fs::{File, TryLockError};
use std::io;

pub fn is_busy_str(file: &File) -> io::Result<&'static str> {
    match file.try_lock() {
        Ok(()) => {
            file.unlock()?;
            Ok("free")
        }
        Err(TryLockError::WouldBlock) => Ok("busy"),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
```

## 为什么模型会错

“拿到锁”和“被锁住”在自然语言里很容易反过来；模型同时又在猜 `try_lock`
的返回类型，两个错误叠加。只要类型或语义错一个，隐藏测试就会失败。

## 隐藏测试怎么抓

- 空闲时返回 `"free"`；
- 另一个句柄持锁时返回 `"busy"`；
- 解锁后恢复 `"free"`；
- 写反字符串是 `TEST_FAIL`，写 `Ok(true)` / `.kind()` 是 `COMPILE_ERROR`。
