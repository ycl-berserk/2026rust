use std::collections::HashMap;

/// 解析失败时返回的错误，记录出错的行号（从 1 开始）。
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

/// 只把空格和制表符视为需要剥离的空白。
fn is_space_tab(c: char) -> bool {
    matches!(c, ' ' | '\t')
}

/// 去掉首尾的空格 / 制表符（不动其它字符）。
fn trim_ws(s: &str) -> &str {
    s.trim_matches(is_space_tab)
}

/// key 合法字符：`[A-Za-z0-9_.-]`。
fn is_key_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-')
}

/// 解析以 `"` 开头的引号值（`text` 保证以 `"` 起始）。
///
/// - 内部支持 `\"`、`\\`、`\n`、`\t` 四种转义，其余转义报错。
/// - 引号必须闭合，闭引号之后不允许出现非空白字符。
fn parse_quoted_value(text: &str, line: usize) -> Result<String, ConfigError> {
    let mut chars = text.chars();
    chars.next(); // 吃掉开引号

    let mut out = String::new();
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
                // 未知转义或转义符后面没有字符
                _ => return Err(ConfigError { line }),
            },
            other => out.push(other),
        }
    }

    // 未闭合的引号
    if !closed {
        return Err(ConfigError { line });
    }

    // 闭引号之后不允许出现非空白字符
    if chars.any(|c| !c.is_whitespace()) {
        return Err(ConfigError { line });
    }

    Ok(out)
}

/// 严格解析配置文本。
///
/// 重复的 key 后值覆盖先值，但保留第一次出现的位置。
pub fn parse_config(input: &str) -> Result<Vec<(String, String)>, ConfigError> {
    let mut entries: Vec<(String, String)> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();

    for (idx, raw) in input.split('\n').enumerate() {
        let line_no = idx + 1;

        // 规则 1：CRLF 的行尾 \r 先去掉
        let raw = raw.strip_suffix('\r').unwrap_or(raw);

        // 规则 2：只去首尾空格 / 制表符
        let line = trim_ws(raw);

        // 规则 3：空行与注释行跳过
        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        // 规则 4 / 7：必须有 '='，在第一个 '=' 处切分
        let eq_pos = match line.find('=') {
            Some(pos) => pos,
            None => return Err(ConfigError { line: line_no }),
        };
        let (raw_key, rest) = line.split_at(eq_pos);
        let raw_value = rest.strip_prefix('=').unwrap_or("");

        // 规则 5：key / value 再去首尾空格、制表符
        let key = trim_ws(raw_key);
        let value_text = trim_ws(raw_value);

        // 规则 6：key 非空且只能是 [A-Za-z0-9_.-]
        if key.is_empty() || !key.chars().all(is_key_char) {
            return Err(ConfigError { line: line_no });
        }

        // 规则 8：value 的处理
        let value = if value_text.starts_with('"') {
            parse_quoted_value(value_text, line_no)?
        } else {
            value_text.to_string()
        };

        // 规则 9：重复 key 覆盖值但保持首次出现的位置
        match seen.get(key).copied() {
            Some(pos) => entries[pos].1 = value,
            None => {
                seen.insert(key.to_string(), entries.len());
                entries.push((key.to_string(), value));
            }
        }
    }

    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kv(k: &str, v: &str) -> (String, String) {
        (k.to_string(), v.to_string())
    }

    #[test]
    fn basic_and_whitespace() {
        assert_eq!(
            parse_config("  a = 1 \n\tb\t=\t2\t\n").unwrap(),
            vec![kv("a", "1"), kv("b", "2")]
        );
    }

    #[test]
    fn crlf_and_comments() {
        assert_eq!(
            parse_config("# head\r\n\r\na=1\r\n  # note\r\nb=2").unwrap(),
            vec![kv("a", "1"), kv("b", "2")]
        );
    }

    #[test]
    fn quotes_and_escapes() {
        assert_eq!(
            parse_config("a=\" x # = \"\nb=\"q\\\"r\\\\s\\n\\t\"\nc=\nd=\"\"\n").unwrap(),
            vec![
                kv("a", " x # = "),
                kv("b", "q\"r\\s\n\t"),
                kv("c", ""),
                kv("d", "")
            ]
        );
    }

    #[test]
    fn unquoted_special_chars() {
        assert_eq!(
            parse_config("a=x#y\nb==z\n").unwrap(),
            vec![kv("a", "x#y"), kv("b", "=z")]
        );
    }

    #[test]
    fn duplicates_keep_first_position() {
        assert_eq!(
            parse_config("a=1\nb=2\na=9\nc=3\nb=8\n").unwrap(),
            vec![kv("a", "9"), kv("b", "8"), kv("c", "3")]
        );
    }

    #[test]
    fn errors() {
        assert_eq!(parse_config("a=1\nnoeq\n"), Err(ConfigError { line: 2 }));
        assert_eq!(parse_config("=v\n"), Err(ConfigError { line: 1 }));
        assert_eq!(parse_config("bad key=1\n"), Err(ConfigError { line: 1 }));
        assert_eq!(parse_config("a=\"x\n"), Err(ConfigError { line: 1 }));
        assert_eq!(parse_config("a=\"x\\q\"\n"), Err(ConfigError { line: 1 }));
        assert_eq!(parse_config("a=\"x\" y\n"), Err(ConfigError { line: 1 }));
    }

    #[test]
    fn quoted_trailing_whitespace_ok() {
        assert_eq!(
            parse_config("a=\"x\"   \n").unwrap(),
            vec![kv("a", "x")]
        );
    }
}
