# 组合题：多个独立部分

> 每个部分都必须实现；任何一处错误都会让隐藏测试失败。


## 第 1 部分（gotcha/tasks/03-122-lock-shared）

# 题目：共享锁与排他锁

实现：

```rust
pub fn try_lock_shared(file: &std::fs::File) -> Result<bool, std::io::Error>;
pub fn try_lock_exclusive(file: &std::fs::File) -> Result<bool, std::io::Error>;
pub fn lock_shared(file: &std::fs::File) -> Result<(), std::io::Error>;
pub fn unlock(file: &std::fs::File) -> Result<(), std::io::Error>;
```

要求：

1. `try_lock_shared`：拿到共享锁返回 `Ok(true)`；被排他锁挡住返回 `Ok(false)`；其它错误 `Err`。
2. `try_lock_exclusive`：拿到排他锁返回 `Ok(true)`；被任何锁挡住返回 `Ok(false)`；其它错误 `Err`。
3. `lock_shared` 阻塞直到拿到共享锁。
4. `unlock` 释放当前句柄持有的锁。
5. 多个句柄可以同时持有共享锁；共享锁存在时排他锁必须失败。
6. 必须使用标准库 `File` 锁 API；不得使用 `unsafe` 或外部 crate。
7. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。


## 第 2 部分（gotcha/tasks/03-124-owned-noop-waker）

# 题目：拥有所有权的 no-op Waker

实现：

```rust
pub fn noop_waker() -> std::task::Waker;
```

要求：

1. 返回一个**拥有所有权**的 `Waker`（不是 `&Waker`）。
2. 它被 `wake()` / `wake_by_ref()` 唤醒时必须是空操作，不得 panic。
3. `clone()` 之后仍然可用。
4. 不得使用 `unsafe`；不得引入外部 crate。
5. 只能使用标准库（Rust 1.91）。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。


## 第 3 部分（gotcha/archive/03-005-grapheme-prefix）

# 题目：按完整规则切分字符簇

实现：

```rust
pub fn prefix_clusters(s: &str, n: usize) -> &str
```

一个**字符簇（cluster）**由“基字符 + 后续附加部分”组成。本题采用下面的简化规则（全部要实现）：

1. **CRLF**：`\r\n` 两个字符算一个 cluster；单独的 `\r` 或 `\n` 各自算一个 cluster。
2. **组合附加符**：下面这些字符会附着到前一个 cluster：
   - `U+0300..=U+036F`
   - `U+1AB0..=U+1AFF`
   - `U+20D0..=U+20FF`
   - `U+FE20..=U+FE2F`
3. **Emoji 肤色修饰符**：`U+1F3FB..=U+1F3FF` 附着到前一个 cluster。
4. **ZWJ 序列**：`U+200D`（零宽连接符）附着到前一个 cluster，并且它后面的**一个字符**也附着到同一个 cluster。
   例如 `👨👩👧` 是一个 cluster。
5. **区域指示符**：`U+1F1E6..=U+1F1FF` 每两个连续字符组成一个 cluster（国旗）；
   落单的一个区域指示符自己算一个 cluster。
6. 如果字符串以附加类字符（组合符 / 肤色修饰符 / ZWJ）开头，它们先组成一个 cluster，
   直到遇到下一个基字符。

要求：

- 返回 `s` 的前 `n` 个 cluster；cluster 不足 `n` 时返回整个 `s`。
- 返回值必须是 `s` 的借用，不能分配新的 `String`。
- 对任意 `s`、任意 `n` 都不得 panic（包括 `n == 0`、`n` 超大、多字节字符）。
- 只能使用标准库；不得使用 `unsafe`。
- 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。

