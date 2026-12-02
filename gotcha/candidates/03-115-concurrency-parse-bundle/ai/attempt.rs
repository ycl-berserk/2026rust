//! Part 1: thread-safe, re-entrant subscriber registry.
//! Part 2: strict configuration parser.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};

// =========================================================================
// 第 1 部分：线程安全可重入注册表
// =========================================================================

type Callback = Arc<dyn Fn(u32) + Send + Sync + 'static>;

#[derive(Default)]
struct Inner {
    next_id: usize,
    entries: HashMap<usize, (i32, Callback)>,
}

pub struct Registry {
    inner: Mutex<Inner>,
}

/// 取锁，即使锁被中毒也继续工作（不 panic）。
fn lock_unpoisoned<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Registry {
    pub fn new() -> Registry {
        Registry {
            inner: Mutex::new(Inner::default()),
        }
    }

    pub fn subscribe(&self, priority: i32, callback: impl Fn(u32) + Send + Sync + 'static) -> usize {
        let cb: Callback = Arc::new(callback);
        let mut g = lock_unpoisoned(&self.inner);
        let id = g.next_id;
        g.next_id += 1;
        g.entries.insert(id, (priority, cb));
        id
    }

    pub fn unsubscribe(&self, id: usize) {
        let mut g = lock_unpoisoned(&self.inner);
        g.entries.remove(&id);
    }

    pub fn emit(&self, value: u32) {
        // 在 emit 开始时确定订阅者集合（快照），随后释放锁再调用回调，
        // 因此回调中可以任意调用 subscribe / unsubscribe / emit，不会死锁。
        let mut snapshot: Vec<(usize, i32, Callback)> = {
            let g = lock_unpoisoned(&self.inner);
            g.entries
                .iter()
                .map(|(&id, (p, cb))| (id, *p, Arc::clone(cb)))
                .collect()
        };
        // priority 从大到小；相同 priority 按 id 从小到大。
        snapshot.sort_by_key(|&(id, p, _)| (Reverse(p), id));
        for (_, _, cb) in &snapshot {
            cb(value);
        }
    }
}

impl Default for Registry {
    fn default() -> Registry {
        Registry::new()
    }
}

// =========================================================================
// 第 2 部分：严格配置解析
// =========================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub line: usize, // 1-based 行号
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "config error at line {}", self.line)
    }
}

impl std::error::Error for ConfigError {}

/// 只去掉首尾的空格和制表符（不做其它空白处理）。
fn trim_space_tab(s: &str) -> &str {
    s.trim_matches(|c: char| c == ' ' || c == '\t')
}

fn is_key_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-'
}

/// 解析以 `"` 开头的完整双引号字符串。
/// 成功返回内容（已处理转义），失败返回 None（引号未闭合 / 非法转义 / 闭引号后有多余内容）。
fn parse_quoted(s: &str) -> Option<String> {
    // s 保证以 '"' 开头
    let mut out = String::new();
    let mut it = s.char_indices();
    it.next(); // 跳过开引号
    let mut closed_at: Option<usize> = None;
    while let Some((i, c)) = it.next() {
        if c == '\\' {
            match it.next() {
                Some((_, '"')) => out.push('"'),
                Some((_, '\\')) => out.push('\\'),
                Some((_, 'n')) => out.push('\n'),
                Some((_, 't')) => out.push('\t'),
                _ => return None, // 未知转义或转义后无字符
            }
        } else if c == '"' {
            closed_at = Some(i + 1);
            break;
        } else {
            out.push(c);
        }
    }
    let after = &s[closed_at?..];
    if !after.chars().all(|c| c == ' ' || c == '\t') {
        return None; // 闭引号后面还有非空白字符
    }
    Some(out)
}

pub fn parse_config(input: &str) -> Result<Vec<(String, String)>, ConfigError> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut pos_of: HashMap<String, usize> = HashMap::new();

    for (idx, raw_line) in input.split('\n').enumerate() {
        let line_no = idx + 1;
        // 规则 1：CRLF 情况下去掉行尾的 \r
        let raw_line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        // 规则 2：只去掉首尾空格 / 制表符
        let line = trim_space_tab(raw_line);
        // 规则 3：空行、以 # 开头的行跳过
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        // 规则 4：在第一个 = 处切分
        let eq = match line.find('=') {
            Some(p) => p,
            None => return Err(ConfigError { line: line_no }),
        };
        let key = trim_space_tab(&line[..eq]);
        let value_raw = trim_space_tab(&line[eq + 1..]);

        // 规则 6：key 非空且只含 [A-Za-z0-9_.-]
        if key.is_empty() || !key.chars().all(is_key_char) {
            return Err(ConfigError { line: line_no });
        }

        // 规则 8：value
        let value = if value_raw.starts_with('"') {
            match parse_quoted(value_raw) {
                Some(v) => v,
                None => return Err(ConfigError { line: line_no }),
            }
        } else {
            // 不带引号：# 和 = 都是普通字符
            value_raw.to_string()
        };

        // 规则 9：重复 key 覆盖值但保留第一次出现的位置
        match pos_of.get(key) {
            Some(&p) => out[p].1 = value,
            None => {
                pos_of.insert(key.to_string(), out.len());
                out.push((key.to_string(), value));
            }
        }
    }

    Ok(out)
}
