# 组合题：多个独立部分

> 下面每个部分都必须实现；隐藏测试逐部分检查，任何一处错误都会失败。


## 第 1 部分：线程安全可重入注册表

# 题目：线程安全、可重入的订阅注册表

实现：

```rust
pub struct Registry {
    // 字段自定
}

impl Registry {
    pub fn new() -> Registry;
    pub fn subscribe(&self, priority: i32, callback: impl Fn(u32) + Send + Sync + 'static) -> usize;
    pub fn unsubscribe(&self, id: usize);
    pub fn emit(&self, value: u32);
}
```

要求：

1. `Registry` 必须满足 `Send + Sync + 'static`，可以被 `std::sync::Arc<Registry>` 共享给多个线程。
2. `subscribe` 返回一个唯一 id（从 0 开始递增）；`unsubscribe` 未知 id 是空操作。
3. `emit` 按 `priority` **从大到小**调用订阅者；`priority` 相同时按订阅顺序（id 从小到大）。
4. 每次 `emit` 的订阅者集合在 `emit` 开始时确定：
   - 回调中新增的订阅者不参与本次 `emit`；
   - 回调中取消的订阅者仍然参与本次 `emit`（集合已确定），下一次不再参与。
5. 回调里可以继续调用 `subscribe` / `unsubscribe` / `emit`（包括递归 `emit`），
   **不得 panic、不得死锁**。
6. 多个线程可以同时调用 `emit`，每个 `emit` 都要完整调用自己的快照，不能丢回调、不能数据竞争。
7. 只能使用标准库；不得使用 `unsafe`；不得在正常路径 panic（包括锁中毒后也要继续工作）。
8. 只输出 `lib.rs`，不要写 `main` 函数，不要改包名。

## 第 2 部分：严格配置解析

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
