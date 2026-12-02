//! 第 1 部分：线程安全、可重入的订阅注册表
//! 第 2 部分：严格的配置解析器

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

// ============================================================================
// 第 1 部分：Registry
// ============================================================================

type Callback = Arc<dyn Fn(u32) + Send + Sync + 'static>;

struct Entry {
    id: usize,
    priority: i32,
    callback: Callback,
}

struct Inner {
    next_id: usize,
    entries: Vec<Entry>,
}

pub struct Registry {
    inner: Mutex<Inner>,
}

/// 锁获取：即使锁中毒也要继续工作，绝不在正常路径 panic。
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Registry {
    pub fn new() -> Registry {
        Registry {
            inner: Mutex::new(Inner {
                next_id: 0,
                entries: Vec::new(),
            }),
        }
    }

    /// 注册一个订阅者，返回唯一 id（从 0 开始递增）。
    /// 不在持锁期间调用任何用户代码。
    pub fn subscribe(
        &self,
        priority: i32,
        callback: impl Fn(u32) + Send + Sync + 'static,
    ) -> usize {
        let callback: Callback = Arc::new(callback);
        let mut inner = lock(&self.inner);
        let id = inner.next_id;
        inner.next_id += 1;
        inner.entries.push(Entry {
            id,
            priority,
            callback,
        });
        id
    }

    /// 取消订阅；未知 id 为空操作。
    pub fn unsubscribe(&self, id: usize) {
        let mut inner = lock(&self.inner);
        inner.entries.retain(|entry| entry.id != id);
    }

    /// 按 priority 从大到小（相同则 id 从小到大）调用订阅者。
    /// 订阅者集合在 emit 开始时以快照方式确定，回调期间的增删不影响本次 emit。
    pub fn emit(&self, value: u32) {
        // 1) 在 emit 开始时取得快照（只克隆 Arc，立即释放锁）。
        let mut snapshot: Vec<(usize, i32, Callback)> = {
            let inner = lock(&self.inner);
            inner
                .entries
                .iter()
                .map(|e| (e.id, e.priority, Arc::clone(&e.callback)))
                .collect()
        };

        // 2) 排序：priority 降序，id 升序。
        snapshot.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

        // 3) 不持锁地调用回调，因此回调里可安全地重入 subscribe/unsubscribe/emit。
        for (_id, _priority, callback) in snapshot {
            callback(value);
        }
    }
}

impl Default for Registry {
    fn default() -> Registry {
        Registry::new()
    }
}

// ============================================================================
// 第 2 部分：严格配置解析
// ============================================================================

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub line: usize, // 1-based 行号
}

/// 只裁剪首尾的空格和制表符（其它空白字符保持原样）。
fn trim_spaces_tabs(s: &str) -> &str {
    s.trim_matches(|c: char| c == ' ' || c == '\t')
}

fn is_key_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-'
}

/// 解析 value：支持带引号 / 不带引号两种形式。
fn parse_value(raw: &str, line: usize) -> Result<String, ConfigError> {
    if raw.starts_with('"') {
        parse_quoted(raw, line)
    } else {
        // 不带引号：`#` 和 `=` 都是普通字符，不做行内注释。
        Ok(trim_spaces_tabs(raw).to_string())
    }
}

/// 解析完整的双引号字符串。
fn parse_quoted(raw: &str, line: usize) -> Result<String, ConfigError> {
    let mut out = String::new();
    let mut chars = raw.chars();
    // 跳过开引号（raw 保证以 '"' 开头）
    chars.next();

    let mut closed = false;
    while let Some(c) = chars.next() {
        match c {
            '"' => {
                closed = true;
                break;
            }
            '\\' => match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                // 其它转义（包括结尾孤立的反斜杠）都非法
                _ => return Err(ConfigError { line }),
            },
            other => out.push(other),
        }
    }

    if !closed {
        // 未闭合的引号
        return Err(ConfigError { line });
    }

    // 闭引号之后不能再有非空白字符
    if chars.any(|c| !c.is_whitespace()) {
        return Err(ConfigError { line });
    }

    Ok(out)
}

pub fn parse_config(input: &str) -> Result<Vec<(String, String)>, ConfigError> {
    let mut result: Vec<(String, String)> = Vec::new();
    let mut positions: HashMap<String, usize> = HashMap::new();

    for (index, raw_line) in input.split('\n').enumerate() {
        let line_no = index + 1;

        // 1) 去掉 CRLF 结尾的 '\r'
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);

        // 2) 只去掉首尾空格 / 制表符
        let line = trim_spaces_tabs(line);

        // 3) 空行与注释行跳过
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        // 4) 必须包含 '='，在第一个 '=' 处切分
        let eq = match line.find('=') {
            Some(pos) => pos,
            None => return Err(ConfigError { line: line_no }),
        };

        // 5) key / value 再各自裁剪首尾空格与制表符
        let key = trim_spaces_tabs(&line[..eq]);
        let raw_value = &line[eq + 1..];

        // 6) key 非空且只含 [A-Za-z0-9_.-]
        if key.is_empty() || !key.chars().all(is_key_char) {
            return Err(ConfigError { line: line_no });
        }

        // 8) 解析 value
        let value = parse_value(raw_value, line_no)?;

        // 9) 重复 key：覆盖旧值，但保持首次出现的位置
        match positions.get(key) {
            Some(&idx) => result[idx].1 = value,
            None => {
                positions.insert(key.to_string(), result.len());
                result.push((key.to_string(), value));
            }
        }
    }

    Ok(result)
}
