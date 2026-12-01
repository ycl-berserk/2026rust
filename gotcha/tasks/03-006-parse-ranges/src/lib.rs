//! 解析 `1,2-4,7` 这样的区间列表。

use std::fmt;

/// 输入不合法。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseError;

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid range list")
    }
}

impl std::error::Error for ParseError {}

/// 把区间描述展开成按出现顺序排列的整数列表。
pub fn parse_ranges(input: &str) -> Result<Vec<u32>, ParseError> {
    if input.trim().is_empty() {
        return Ok(Vec::new());
    }

    let mut values = Vec::new();
    for item in input.split(',') {
        let item = item.trim();
        if item.is_empty() {
            return Err(ParseError);
        }
        match item.split_once('-') {
            Some((start, end)) => {
                if end.contains('-') {
                    return Err(ParseError);
                }
                let start = parse_number(start)?;
                let end = parse_number(end)?;
                if start > end {
                    return Err(ParseError);
                }
                for value in start..=end {
                    values.push(value);
                }
            }
            None => values.push(parse_number(item)?),
        }
    }
    Ok(values)
}

fn parse_number(text: &str) -> Result<u32, ParseError> {
    let text = text.trim();
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ParseError);
    }
    text.parse::<u32>().map_err(|_| ParseError)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_ranges() {
        assert_eq!(parse_ranges("1,3-5").unwrap(), vec![1, 3, 4, 5]);
        assert_eq!(parse_ranges("").unwrap(), Vec::<u32>::new());
        assert_eq!(parse_ranges("2-1"), Err(ParseError));
    }
}
