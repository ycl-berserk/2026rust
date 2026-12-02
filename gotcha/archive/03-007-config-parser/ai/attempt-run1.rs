use std::collections::HashMap;

/// 解析错误。`line` 为 1-based 的出错行号。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError {
    pub line: usize,
}

/// 严格解析配置文本。
///
/// - 按 `\n` 分行，行尾的单个 `\r`（CRLF）会被去掉；
/// - 只修剪 `' '` 与 `'\t'`；
/// - 空行与以 `#` 开头的行视为注释；
/// - 其余行按第一个 `=` 切分为 key / value；
/// - key 必须非空且只含 `[A-Za-z0-9_.-]`；
/// - value 支持带引号的转义字符串（`\"`、`\\`、`\n`、`\t`）；
/// - 重复 key 后值覆盖前值，但保持第一次出现的位置。
pub fn parse_config(input: &str) -> Result<Vec<(String, String)>, ConfigError> {
    let mut entries: Vec<(String, String)> = Vec::new();
    let mut positions: HashMap<String, usize> = HashMap::new();

    for (idx, raw_line) in input.split('\n').enumerate() {
        let line_no = idx + 1;
        let content = trim_ws(strip_cr(raw_line));

        // 规则 3：空行 / 注释行
        if content.is_empty() || content.starts_with('#') {
            continue;
        }

        // 规则 4 / 7：必须包含 '='，在第一个 '=' 处切分
        let eq = match content.find('=') {
            Some(p) => p,
            None => return Err(ConfigError { line: line_no }),
        };

        // '=' 是单字节 ASCII，偏移量一定是合法的字符边界
        let key = trim_ws(&content[..eq]);
        let value_text = trim_ws(&content[eq + 1..]);

        // 规则 6：key 校验
        if !is_valid_key(key) {
            return Err(ConfigError { line: line_no });
        }

        // 规则 8：value 解析
        let value = parse_value(value_text, line_no)?;

        // 规则 9：重复 key 覆盖值，位置保持首次出现
        match positions.get(key) {
            Some(&pos) => {
                if let Some(entry) = entries.get_mut(pos) {
                    entry.1 = value;
                }
            }
            None => {
                positions.insert(key.to_string(), entries.len());
                entries.push((key.to_string(), value));
            }
        }
    }

    Ok(entries)
}

/// 去掉行尾的一个 `\r`（CRLF）。
fn strip_cr(line: &str) -> &str {
    match line.strip_suffix('\r') {
        Some(rest) => rest,
        None => line,
    }
}

/// 只去掉首尾的空格与制表符。
fn trim_ws(s: &str) -> &str {
    s.trim_matches(|c| c == ' ' || c == '\t')
}

/// key 必须非空，且只由 `[A-Za-z0-9_.-]` 组成。
fn is_valid_key(key: &str) -> bool {
    !key.is_empty()
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-')
}

/// 解析 value：
/// - 不以 `"` 开头：原样返回（`#`、`=` 都是普通字符）；
/// - 以 `"` 开头：解析完整双引号串，支持 `\"`、`\\`、`\n`、`\t`；
///   闭引号之后只允许空格 / 制表符。
fn parse_value(text: &str, line: usize) -> Result<String, ConfigError> {
    let mut chars = text.chars();

    if chars.next() != Some('"') {
        // 不带引号的普通值（可能是空值）
        return Ok(text.to_string());
    }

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
                _ => return Err(ConfigError { line }), // 非法转义 / 转义后立即结束
            },
            other => out.push(other),
        }
    }

    if !closed {
        return Err(ConfigError { line }); // 引号未闭合
    }

    // 闭引号之后不允许出现非空白字符
    if chars.any(|c| c != ' ' && c != '\t') {
        return Err(ConfigError { line });
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn err(line: usize) -> ConfigError {
        ConfigError { line }
    }

    #[test]
    fn basic_and_crlf() {
        let cfg = "a = 1\r\nb=2\n";
        assert_eq!(
            parse_config(cfg),
            Ok(vec![("a".to_string(), "1".to_string()), ("b".to_string(), "2".to_string())])
        );
    }

    #[test]
    fn comments_blanks_and_trailing() {
        let cfg = "# hi\n\n  \n \t \nkey = val # not comment\n";
        assert_eq!(
            parse_config(cfg),
            Ok(vec![("key".to_string(), "val # not comment".to_string())])
        );
    }

    #[test]
    fn quoted_and_escapes() {
        let cfg = "a = \"x y= #\"\nb=\"q\\\"w\\\\e\\nr\\tt\"\nc=\"\"\nd=\n";
        assert_eq!(
            parse_config(cfg),
            Ok(vec![
                ("a".to_string(), "x y= #".to_string()),
                ("b".to_string(), "q\"w\\e\nt\t".to_string()),
                ("c".to_string(), String::new()),
                ("d".to_string(), String::new()),
            ])
        );
    }

    #[test]
    fn duplicate_keeps_first_position() {
        let cfg = "a=1\nb=2\na=3\n";
        assert_eq!(
            parse_config(cfg),
            Ok(vec![("a".to_string(), "3".to_string()), ("b".to_string(), "2".to_string())])
        );
    }

    #[test]
    fn errors() {
        assert_eq!(parse_config("ok=1\nno-equals\n"), Err(err(2)));
        assert_eq!(parse_config("bad key=1\n"), Err(err(1)));
        assert_eq!(parse_config("=1\n"), Err(err(1)));
        assert_eq!(parse_config("a=\"x\\y\"\n"), Err(err(1)));
        assert_eq!(parse_config("a=\"unclosed\n"), Err(err(1)));
        assert_eq!(parse_config("a=\"x\" y\n"), Err(err(1)));
        assert_eq!(parse_config("a=\"x\\\"\n"), Err(err(1)));
    }

    #[test]
    fn empty_input() {
        assert_eq!(parse_config(""), Ok(vec![]));
        assert_eq!(parse_config("\n\n"), Ok(vec![]));
    }
}
