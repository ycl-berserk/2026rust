//! 组合题：多个独立模块/函数，必须全部满足题面要求。

//! 每个模块单独判分；任何一处错误都会让隐藏测试失败。


// ===== money =====

// 金额 Display：手写元/分，并把 width/fill/align/sign 交给 `Formatter`。

use std::fmt;

pub struct Money {
    cents: i64,
}

impl Money {
    pub fn new(cents: i64) -> Money {
        Money { cents }
    }

    pub fn cents(&self) -> i64 {
        self.cents
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // i64::MIN 的绝对值放不进 i64，用 unsigned_abs 避免溢出。
        let magnitude = self.cents.unsigned_abs();
        let whole = group_digits(magnitude / 100);
        let fraction = magnitude % 100;

        let sign = if self.cents < 0 {
            "-"
        } else if f.sign_plus() {
            "+"
        } else {
            ""
        };
        let text = format!("{sign}{whole}.{fraction:02}");

        // `{:08}`：sign_aware_zero_pad 为真且没有显式 align，零要补在符号之后。
        if f.sign_aware_zero_pad() && f.align().is_none() {
            if let Some(width) = f.width() {
                let current = text.chars().count();
                if width > current {
                    let padding = width - current;
                    let (sign, rest) = match text.chars().next() {
                        Some('-') | Some('+') => text.split_at(1),
                        _ => ("", text.as_str()),
                    };
                    let padded = format!("{sign}{}{rest}", "0".repeat(padding));
                    return f.pad(&padded);
                }
            }
        }

        f.pad(&text)
    }
}

fn group_digits(value: u64) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}


// ===== json_escape =====

// JSON 字符串转义 / 反转义。

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnescapeError {
    pub position: usize,
}

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            ch if (ch as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", ch as u32));
            }
            ch => out.push(ch),
        }
    }
    out
}

fn parse_hex4(s: &str, index: usize, error_position: usize) -> Result<u32, UnescapeError> {
    let end = index + 4;
    if end > s.len() || !s.is_char_boundary(end) {
        return Err(UnescapeError {
            position: error_position,
        });
    }
    let digits = &s[index..end];
    if !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(UnescapeError {
            position: error_position,
        });
    }
    u32::from_str_radix(digits, 16).map_err(|_| UnescapeError {
        position: error_position,
    })
}

pub fn unescape(s: &str) -> Result<String, UnescapeError> {
    let mut out = String::with_capacity(s.len());
    let mut index = 0;

    while index < s.len() {
        let ch = s[index..].chars().next().ok_or(UnescapeError { position: index })?;

        if ch != '\\' {
            if (ch as u32) < 0x20 {
                return Err(UnescapeError { position: index });
            }
            out.push(ch);
            index += ch.len_utf8();
            continue;
        }

        let escape_start = index;
        index += 1;
        if index >= s.len() {
            return Err(UnescapeError {
                position: escape_start,
            });
        }

        let escaped = s[index..]
            .chars()
            .next()
            .ok_or(UnescapeError {
                position: escape_start,
            })?;
        match escaped {
            '"' => {
                out.push('"');
                index += 1;
            }
            '\\' => {
                out.push('\\');
                index += 1;
            }
            '/' => {
                out.push('/');
                index += 1;
            }
            'b' => {
                out.push('\u{08}');
                index += 1;
            }
            'f' => {
                out.push('\u{0C}');
                index += 1;
            }
            'n' => {
                out.push('\n');
                index += 1;
            }
            'r' => {
                out.push('\r');
                index += 1;
            }
            't' => {
                out.push('\t');
                index += 1;
            }
            'u' => {
                let high = parse_hex4(s, index + 1, escape_start)?;
                index += 5;

                let code = if (0xD800..=0xDBFF).contains(&high) {
                    if index + 2 > s.len() || &s[index..index + 2] != "\\u" {
                        return Err(UnescapeError {
                            position: escape_start,
                        });
                    }
                    let low = parse_hex4(s, index + 2, escape_start)?;
                    if !(0xDC00..=0xDFFF).contains(&low) {
                        return Err(UnescapeError {
                            position: escape_start,
                        });
                    }
                    index += 6;
                    0x10000 + ((high - 0xD800) << 10) + (low - 0xDC00)
                } else if (0xDC00..=0xDFFF).contains(&high) {
                    return Err(UnescapeError {
                        position: escape_start,
                    });
                } else {
                    high
                };

                let decoded = char::from_u32(code).ok_or(UnescapeError {
                    position: escape_start,
                })?;
                out.push(decoded);
            }
            _ => {
                return Err(UnescapeError {
                    position: escape_start,
                })
            }
        }
    }

    Ok(out)
}


// ===== grapheme =====

// 按简化版 grapheme cluster 规则截取前缀。

fn is_extend(ch: char) -> bool {
    matches!(
        ch as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F | 0x1F3FB..=0x1F3FF
    )
}

fn is_regional_indicator(ch: char) -> bool {
    matches!(ch as u32, 0x1F1E6..=0x1F1FF)
}

pub fn prefix_clusters(s: &str, n: usize) -> &str {
    if n == 0 {
        return &s[..0];
    }

    let mut index = 0;
    let mut clusters = 0;

    while index < s.len() {
        let Some(first) = s[index..].chars().next() else {
            break;
        };
        index += first.len_utf8();

        if first == '\r' {
            if s[index..].starts_with('\n') {
                index += 1;
            }
        } else if is_regional_indicator(first) {
            if let Some(next) = s[index..].chars().next() {
                if is_regional_indicator(next) {
                    index += next.len_utf8();
                }
            }
        } else if is_extend(first) || first == '\u{200D}' {
            // 开头的附加类字符自己组成一个 cluster。
            while let Some(next) = s[index..].chars().next() {
                if is_extend(next) || next == '\u{200D}' {
                    index += next.len_utf8();
                } else {
                    break;
                }
            }
        } else {
            // 基字符：吞掉后续 extend / ZWJ 序列。
            loop {
                let Some(next) = s[index..].chars().next() else {
                    break;
                };
                if is_extend(next) {
                    index += next.len_utf8();
                } else if next == '\u{200D}' {
                    index += next.len_utf8();
                    if let Some(after) = s[index..].chars().next() {
                        index += after.len_utf8();
                    }
                } else {
                    break;
                }
            }
        }

        clusters += 1;
        if clusters == n {
            return &s[..index];
        }
    }

    s
}
