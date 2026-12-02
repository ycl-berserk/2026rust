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


## 第 2 部分（gotcha/archive/03-007-config-parser）

# 题目：严格的配置解析器

实现：

```rust
pub fn parse_config(input: &str) -> Result<Vec<(String, String)>, ConfigError>

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub line: usize, // 1-based 行号
}
```

解析规则（必须全部满足）：

1. 按 `\n` 分行；如果行尾有 `\r`（CRLF），先去掉这个 `\r`。
2. 每行只去掉首尾的**空格和制表符**（`' '` / `'\t'`，不要去掉其它字符）。
3. 去掉首尾空白后，空行、以及以 `#` 开头的行是注释，跳过。
4. 其余行必须包含 `=`；在**第一个** `=` 处切成 key 和 value。
5. key 和 value 各自再去掉首尾的空格 / 制表符。
6. key 不能为空，且只能由 `[A-Za-z0-9_.-]` 组成，否则返回 `Err(ConfigError { line })`。
7. 没有 `=` 的行返回 `Err(ConfigError { line })`。
8. value 的规则：
   - 不带引号时：去掉首尾空格 / 制表符；`#` 和 `=` 都是普通字符（不支持行内注释）。
   - 以 `"` 开头时：必须是一个完整的双引号字符串，闭引号后面不能再有非空白字符；
     内部支持 `\"`、`\\`、`\n`、`\t` 四种转义，其它转义、未闭合的引号都返回
     `Err(ConfigError { line })`；引号内的空格、`#`、`=` 原样保留。
   - 空 value（`a=`）和空引号（`a=""`）都合法，结果都是空字符串。
9. 重复 key：后出现的值覆盖先出现的值，但该 key 在结果中的**位置保持第一次出现的位置**。
10. 不得 panic；只能使用标准库；不得使用 `unsafe`。
11. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。

