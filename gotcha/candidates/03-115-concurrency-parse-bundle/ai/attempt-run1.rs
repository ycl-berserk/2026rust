//! 组合题：第 1 部分（线程安全可重入注册表）+ 第 2 部分（严格配置解析）

// ============================================================
// 第 1 部分：线程安全、可重入的订阅注册表
// ============================================================

use std::sync::{Arc, Mutex, MutexGuard};

type Callback = Arc<dyn Fn(u32) + Send + Sync + 'static>;

struct Entry {
    id: usize,
    priority: i32,
    callback: Callback,
}

struct State {
    next_id: usize,
    entries: Vec<Entry>,
}

pub struct Registry {
    state: Mutex<State>,
}

impl Registry {
    pub fn new() -> Registry {
        Registry {
            state: Mutex::new(State {
                next_id: 0,
                entries: Vec::new(),
            }),
        }
    }

    /// 加锁；锁中毒时仍然返回内部数据，保证不 panic、能继续工作。
    fn lock_state(&self) -> MutexGuard<'_, State> {
        match self.state.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    pub fn subscribe(
        &self,
        priority: i32,
        callback: impl Fn(u32) + Send + Sync + 'static,
    ) -> usize {
        let callback: Callback = Arc::new(callback);
        let mut state = self.lock_state();
        let id = state.next_id;
        state.next_id += 1;
        state.entries.push(Entry {
            id,
            priority,
            callback,
        });
        id
    }

    pub fn unsubscribe(&self, id: usize) {
        let mut state = self.lock_state();
        state.entries.retain(|entry| entry.id != id);
    }

    pub fn emit(&self, value: u32) {
        // 在 emit 开始时确定本次的订阅者快照，随后立即释放锁，
        // 因此回调中可以自由调用 subscribe / unsubscribe / emit（含递归），
        // 不会死锁，也不会影响本次已确定的集合。
        let snapshot: Vec<Callback> = {
            let mut state = self.lock_state();
            let mut ordered: Vec<&Entry> = state.entries.iter().collect();
            // priority 从大到小；priority 相同时按 id（订阅顺序）从小到大
            ordered.sort_by(|a, b| {
                b.priority
                    .cmp(&a.priority)
                    .then_with(|| a.id.cmp(&b.id))
            });
            ordered
                .into_iter()
                .map(|entry| Arc::clone(&entry.callback))
                .collect()
        };

        for callback in snapshot {
            callback(value);
        }
    }
}

impl Default for Registry {
    fn default() -> Registry {
        Registry::new()
    }
}

// ============================================================
// 第 2 部分：严格配置解析
// ============================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub line: usize, // 1-based 行号
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "config error on line {}", self.line)
    }
}

impl std::error::Error for ConfigError {}

/// 只把空格和制表符视为“空白”
fn is_blank(c: char) -> bool {
    c == ' ' || c == '\t'
}

/// 只去掉首尾的空格 / 制表符
fn trim_blank(s: &str) -> &str {
    s.trim_matches(is_blank)
}

fn is_key_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-'
}

/// 解析以 `"` 开头的值；`s` 已经过首尾空白裁剪。
fn parse_quoted(s: &str, line: usize) -> Result<String, ConfigError> {
    let mut chars = s.chars();
    // 消费开头的引号
    chars.next();

    let mut out = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                // 闭引号之后只允许空白
                if chars.all(is_blank) {
                    return Ok(out);
                }
                return Err(ConfigError { line });
            }
            '\\' => match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                // 其它转义（包括行尾孤立的 `\`）都是错误
                _ => return Err(ConfigError { line }),
            },
            _ => out.push(c),
        }
    }

    // 未闭合的引号
    Err(ConfigError { line })
}

pub fn parse_config(input: &str) -> Result<Vec<(String, String)>, ConfigError> {
    let mut result: Vec<(String, String)> = Vec::new();

    for (index, raw) in input.split('\n').enumerate() {
        let line_no = index + 1;

        // CRLF：去掉行尾单个 '\r'
        let raw = raw.strip_suffix('\r').unwrap_or(raw);

        // 只去掉首尾空格 / 制表符
        let line = trim_blank(raw);

        // 空行、注释行
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        // 必须有 '='，在第一个 '=' 处切分
        let eq_pos = match line.find('=') {
            Some(pos) => pos,
            None => return Err(ConfigError { line: line_no }),
        };

        let key = trim_blank(&line[..eq_pos]);
        let value_raw = trim_blank(&line[eq_pos + 1..]);

        // key 非空且字符集受限
        if key.is_empty() || !key.chars().all(is_key_char) {
            return Err(ConfigError { line: line_no });
        }

        let value = if value_raw.starts_with('"') {
            parse_quoted(value_raw, line_no)?
        } else {
            // 不带引号：'#' 与 '=' 都是普通字符
            value_raw.to_string()
        };

        match result.iter_mut().find(|(k, _)| k == key) {
            Some(slot) => slot.1 = value, // 覆盖值，但保持首次出现的位置
            None => result.push((key.to_string(), value)),
        }
    }

    Ok(result)
}
