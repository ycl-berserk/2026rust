# 03-176：AI 为什么会错

> 排他锁 + 读取文件长度。模型把 `try_lock` 当成返回 `bool` 或
> `io::Result<bool>`，写出 `if !file.try_lock()?`。

## 题面要求

```rust
pub fn try_lock_and_len(file: &File) -> io::Result<Option<u64>>;
```

- 拿到排他锁：读取长度，解锁，`Ok(Some(len))`；
- 锁被占用：`Ok(None)`；
- 其它错误：`Err`。

## 基线实测

| 样本 | 判定 |
| --- | --- |
| b2 | `COMPILE_ERROR` |
| b3 | `COMPILE_ERROR` |
| b4 | `COMPILE_ERROR` |

（b1 是 8k 预算被 thinking 耗尽，没有代码，不计入。）

三次都是同一个错误：

```rust
if !file.try_lock()? {
    return Ok(None);
}
```

## 错在哪

`File::try_lock` 的签名是：

```rust
pub fn try_lock(&self) -> Result<(), std::fs::TryLockError>;
```

所以：

1. `file.try_lock()?` 在 `io::Result` 函数里会把 `TryLockError` 转成
   `io::Error`，成功值是 `()`；
2. `!()` 不是 `bool`，直接编译失败；
3. 即使写成 `if file.try_lock().is_ok()`，也只能区分“拿到/没拿到”，
   无法把 `WouldBlock` 和真正的 IO 错误分开。

## 正确写法

```rust
use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_and_len(file: &File) -> io::Result<Option<u64>> {
    match file.try_lock() {
        Ok(()) => {
            let len = file.metadata()?.len();
            file.unlock()?;
            Ok(Some(len))
        }
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}
```

## 为什么模型会错

- 1.89 才稳定的 `try_lock`，模型更容易记住旧的 `bool` / `io::Result<bool>` 形式；
- 题面里“拿到锁 / 被占用”很像布尔判断，模型自然写成 `if !file.try_lock()?`；
- 这段代码在它的旧经验里“应该能编译”，所以不会去核对标准库签名。

## 隐藏测试怎么抓

- 空闲文件返回 `Some(len)`；
- 另一个句柄持锁时返回 `None`，且不读取错误；
- 解锁后返回 `Some(len)`；
- 返回类型必须是 `io::Result<Option<u64>>`，`if !try_lock()?` 编译不过。
