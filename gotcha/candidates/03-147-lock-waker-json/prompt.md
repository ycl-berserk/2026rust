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


## 第 3 部分（gotcha/archive/03-003-json-escape）

# 题目：JSON 字符串转义与反转义

实现两个函数：

```rust
pub fn escape(s: &str) -> String;
pub fn unescape(s: &str) -> Result<String, UnescapeError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnescapeError {
    pub position: usize, // 0-based 字节偏移
}
```

## escape 规则

1. `"` → `\"`
2. `\` → `\\`
3. `\n` → `\n`（两个字符：反斜杠 + n）
4. `\r` → `\r`
5. `\t` → `\t`
6. `U+0008` → `\b`
7. `U+000C` → `\f`
8. 其它 `U+0000..=U+001F` → `\u00xx`，`xx` 是**小写**十六进制，固定 4 位
9. 其它所有字符原样输出（包括 `/`、`U+007F`、中文、emoji）

## unescape 规则

1. 支持 `\"`、`\\`、`\/`、`\b`、`\f`、`\n`、`\r`、`\t`。
2. 支持 `\uXXXX`（4 位十六进制，大小写都行）；代理对 `\uD800..=\uDBFF` + `\uDC00..=\uDFFF`
   必须合并成一个字符（例如 `\uD83D\uDE00` → `😀`）。
3. 以下情况返回 `Err(UnescapeError { position })`，**不得 panic**：
   - 非法转义（如 `\q`）；
   - `\u` 后面不足 4 位、或含非十六进制字符；
   - 单独的代理项（只有高位或只有低位）；
   - 字符串末尾只有反斜杠；
   - 输入里出现未转义的 `U+0000..=U+001F` 控制字符。
4. `position` 是**出错转义序列开头反斜杠的字节偏移**；对于未转义控制字符，
   `position` 是该控制字符本身的字节偏移。
5. 只能使用标准库；不得使用 `unsafe`。
6. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。

