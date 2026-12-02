use std::collections::HashMap;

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

/// 只去掉首尾的空格和制表符（' ' / '\t'），其它空白字符不动。
fn trim_spaces(s: &str) -> &str {
    s.trim_matches(|c| c == ' ' || c == '\t')
}

/// key 必须非空且只由 [A-Za-z0-9_.-] 组成。
fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.bytes().all(|b| {
            matches!(
                b,
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-'
            )
        })
}

/// 解析以 `"` 开头的引号值。`raw` 的第一个字符保证是 `"`。
/// 成功返回解出的内容；格式非法（未闭合、非法转义、闭引号后有非空白字符）返回 None。
fn parse_quoted(raw: &str) -> Option<String> {
    let chars: Vec<char> = raw.chars().collect();
    let mut out = String::new();
    let mut i = 1usize; // 跳过开头的 "
    let mut closed = false;

    while i < chars.len() {
        match chars[i] {
            '"' => {
                closed = true;
                i += 1;
                break;
            }
            '\\' => {
                i += 1;
                if i >= chars.len() {
                    // 悬空的反斜杠：未闭合的字符串
                    return None;
                }
                match chars[i] {
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    _ => return None, // 其它转义一律非法
                }
                i += 1;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }

    if !closed {
        return None;
    }

    // 闭引号之后不允许再有非空白字符
    let rest_ok = chars[i..].iter().all(|c| c.is_whitespace());
    if rest_ok {
        Some(out)
    } else {
        None
    }
}

pub fn parse_config(input: &str) -> Result<Vec<(String, String)>, ConfigError> {
    let mut entries: Vec<(String, String)> = Vec::new();
    // key -> 第一次出现时在 entries 中的下标
    let mut seen: HashMap<String, usize> = HashMap::new();

    for (idx, raw_line) in input.split('\n').enumerate() {
        let line_no = idx + 1;

        // 1. 处理 CRLF
        let line = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        // 2. 只去掉首尾空格 / 制表符
        let line = trim_spaces(line);

        // 3. 空行与注释行
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        // 4. 在第一个 '=' 处切分
        let (raw_key, raw_value) = match line.find('=') {
            Some(pos) => (&line[..pos], &line[pos + 1..]),
            None => return Err(ConfigError { line: line_no }),
        };

        // 5. key / value 各自再去掉首尾空格 / 制表符
        let key = trim_spaces(raw_key);
        let value = trim_spaces(raw_value);

        // 6. key 校验
        if !valid_key(key) {
            return Err(ConfigError { line: line_no });
        }

        // 8. value 解析
        let value = if value.starts_with('"') {
            match parse_quoted(value) {
                Some(v) => v,
                None => return Err(ConfigError { line: line_no }),
            }
        } else {
            value.to_string()
        };

        // 9. 重复 key：覆盖值但保持首次出现的位置
        match seen.get(key) {
            Some(&pos) => {
                if let Some(slot) = entries.get_mut(pos) {
                    slot.1 = value;
                }
            }
            None => {
                seen.insert(key.to_string(), entries.len());
                entries.push((key.to_string(), value));
            }
        }
    }

    Ok(entries)
}
