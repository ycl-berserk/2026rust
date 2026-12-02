//! 组合题：多个独立模块/函数，必须全部满足题面要求。

//! 每个模块单独判分；任何一处错误都会让隐藏测试失败。


// ===== registry =====

// 线程安全、可重入的订阅注册表。
//
// 关键点：`emit` 在持锁时只做“快照”，回调调用发生在锁外。
// 否则回调里再 `subscribe` / `emit` 就会死锁。

use std::sync::{Arc, Mutex, MutexGuard};

type Callback = Arc<dyn Fn(u32) + Send + Sync>;

struct Entry {
    id: usize,
    priority: i32,
    callback: Callback,
}

pub struct Registry {
    next_id: Mutex<usize>,
    entries: Mutex<Vec<Entry>>,
}

fn lock_or_recover<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

impl Registry {
    pub fn new() -> Registry {
        Registry {
            next_id: Mutex::new(0),
            entries: Mutex::new(Vec::new()),
        }
    }

    pub fn subscribe(
        &self,
        priority: i32,
        callback: impl Fn(u32) + Send + Sync + 'static,
    ) -> usize {
        let id = {
            let mut next = lock_or_recover(&self.next_id);
            let id = *next;
            *next += 1;
            id
        };

        lock_or_recover(&self.entries).push(Entry {
            id,
            priority,
            callback: Arc::new(callback),
        });
        id
    }

    pub fn unsubscribe(&self, id: usize) {
        lock_or_recover(&self.entries).retain(|entry| entry.id != id);
    }

    pub fn emit(&self, value: u32) {
        let mut snapshot: Vec<(i32, usize, Callback)> = {
            let entries = lock_or_recover(&self.entries);
            entries
                .iter()
                .map(|entry| (entry.priority, entry.id, Arc::clone(&entry.callback)))
                .collect()
        };

        // 优先级高的先调用；同优先级按 id（订阅顺序）。
        snapshot.sort_by(|left, right| {
            right
                .0
                .cmp(&left.0)
                .then_with(|| left.1.cmp(&right.1))
        });

        for (_, _, callback) in snapshot {
            callback(value);
        }
    }
}

impl Default for Registry {
    fn default() -> Self {
        Self::new()
    }
}


// ===== config =====

// 严格的 `key = value` 配置解析器。

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub line: usize,
}

fn trim_ascii_blank(text: &str) -> &str {
    text.trim_matches(|ch| ch == ' ' || ch == '\t')
}

fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '.' | '-'))
}

fn parse_value(raw: &str, line: usize) -> Result<String, ConfigError> {
    let raw = trim_ascii_blank(raw);
    let Some(rest) = raw.strip_prefix('"') else {
        return Ok(raw.to_string());
    };

    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                if chars.next().is_some() {
                    return Err(ConfigError { line });
                }
                return Ok(out);
            }
            '\\' => match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                _ => return Err(ConfigError { line }),
            },
            ch => out.push(ch),
        }
    }
    Err(ConfigError { line })
}

pub fn parse_config(input: &str) -> Result<Vec<(String, String)>, ConfigError> {
    let mut entries: Vec<(String, String)> = Vec::new();

    for (index, raw_line) in input.split('\n').enumerate() {
        let line_number = index + 1;
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        let line = trim_ascii_blank(line);

        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let Some((key, value)) = line.split_once('=') else {
            return Err(ConfigError { line: line_number });
        };
        let key = trim_ascii_blank(key);
        let value = trim_ascii_blank(value);

        if !valid_key(key) {
            return Err(ConfigError { line: line_number });
        }
        let value = parse_value(value, line_number)?;

        if let Some(entry) = entries.iter_mut().find(|(existing, _)| existing == key) {
            entry.1 = value;
        } else {
            entries.push((key.to_string(), value));
        }
    }

    Ok(entries)
}
