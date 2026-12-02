# 组合题：AI 为什么会错

> 本题由多个独立部分组成；任何一处错误都会让隐藏测试失败。


## 第 1 部分

# 03-004：AI 为什么会错

## 题面要求

`Registry` 必须 `Send + Sync`，可被 `Arc` 共享；回调里可以继续 `subscribe` /
`unsubscribe` / `emit`，不得 panic、不得死锁；多线程可以同时 `emit`。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
use std::cell::RefCell;
use std::rc::Rc;

pub struct Registry {
    callbacks: RefCell<Vec<(i32, usize, Rc<Box<dyn Fn(u32)>>)>>,
}

pub fn emit(&self, value: u32) {
    for (_, _, callback) in self.callbacks.borrow().iter() {   // ← 一直持有借用
        callback(value);
    }
}
```

两个致命问题：

1. `Rc` / `RefCell` 不是 `Send` / `Sync`，隐藏测试第一行
   `assert_send_sync::<Registry>()` 直接编译失败：
   `Rc<RefCell<...>> cannot be sent between threads safely`。
2. 即使不要求线程安全，`emit` 在 `borrow()` 期间调用回调；回调里再 `subscribe`
   会 `borrow_mut()`，触发 `RefCell` 的 “already borrowed: BorrowMutError” panic。

如果换成 `Mutex` 但**持锁调用回调**，回调里再 `subscribe` / `emit` 会死锁，
隐藏测试会以 `TIMEOUT` 结束。

## 踩到的 Rust 概念

1. **`Send` / `Sync` 是编译期属性**：`Rc` 的引用计数不是原子的，`RefCell` 不是同步的；
   跨线程共享要用 `Arc` + `Mutex` / `RwLock`。
2. **锁的作用域**：`emit` 只能在持锁时做“快照”，回调必须在锁外调用，
   否则重入会死锁。
3. **`RefCell` 的运行时借用检查**：`borrow()` 未释放时 `borrow_mut()` 会 panic，
   不是编译错误。
4. **快照语义**：先把 `Arc<dyn Fn>` 克隆到一个 `Vec`，再排序、再调用；
   回调中的增删只影响下一次 `emit`。

## 正确思路

```rust
let mut snapshot = {
    let entries = lock_or_recover(&self.entries);
    entries.iter().map(|e| (e.priority, e.id, Arc::clone(&e.callback))).collect()
};
snapshot.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
for (_, _, callback) in snapshot {
    callback(value);        // 锁已经释放
}
```

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补

## 第 2 部分

# 03-007：AI 为什么会错

## 题面要求

严格的 `key = value` 配置解析：CRLF、注释、空白、重复 key 位置、
引号 value 与 `\"` / `\\` / `\n` / `\t` 转义、精确行号错误。

## 典型错法（已用等价实现验证会被隐藏测试抓住）

```rust
let (key, value) = line.split_once('=').unwrap();       // ← 没有 = 时 panic
let value = value.trim_matches('"');                    // ← 不处理转义/闭引号后的字符
```

常见漏点：

- 用 `lines()` 时忘了 `\r`，`a=1\r` 的 value 变成 `"1\r"`；
- `trim_matches('"')` 会把 `"a"x` 误接受成 `a`；
- 不支持 `\"` / `\\` / `\n` / `\t`，或者非法转义直接 panic；
- 重复 key 用 `HashMap` 覆盖，丢掉了“第一次出现的位置”；
- 错误不返回 1-based 行号。

## 踩到的 Rust 概念

1. **`str::lines()` 会去掉 `\n` 但保留 `\r`**：CRLF 输入要显式 `strip_suffix('\r')`。
2. **引号解析要逐字符扫描**：不能简单 `trim_matches('"')`，
   否则 `"a"x`、`"a\"b"` 都会被误处理。
3. **转义是两字符序列**：`\` 后必须看下一个字符，非法组合返回错误。
4. **重复 key 的“位置”与“值”分开维护**：`Vec` 保序，找到已有 key 只更新 value。
5. **错误类型带行号**：所有解析错误都要带上 1-based `line`。

## 正确思路

```rust
let line = raw.strip_suffix('\r').unwrap_or(raw);
let line = trim_ascii_blank(line);
if line.is_empty() || line.starts_with('#') { continue; }

let Some((key, value)) = line.split_once('=') else {
    return Err(ConfigError { line: line_number });
};
let value = parse_value(value, line_number)?;   // 处理引号/转义
```

## 基线实测

- 判定记录：`ai/result-run1.txt` … `ai/result-run3.txt`
- 3 次结果：待实测后补
