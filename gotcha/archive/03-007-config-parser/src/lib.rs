//! 严格的 `key = value` 配置解析器。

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_and_duplicate() {
        assert_eq!(
            parse_config("a=1\nb=2\na=3").unwrap(),
            vec![
                ("a".to_string(), "3".to_string()),
                ("b".to_string(), "2".to_string())
            ]
        );
    }

    #[test]
    fn rejects_bad_key_with_line() {
        assert_eq!(
            parse_config("# c\n\nbad key=1"),
            Err(ConfigError { line: 3 })
        );
    }
}
