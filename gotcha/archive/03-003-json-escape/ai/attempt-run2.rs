//! JSON 字符串转义（escape）与反转义（unescape）。
//!
//! 仅依赖标准库，不使用 `unsafe`，所有代码路径均不 panic。

use std::error::Error;
use std::fmt;

/// 反转义失败。
///
/// `position` 是 0-based **字节**偏移：
/// * 转义序列出错时，指向该转义序列开头的反斜杠；
/// * 未转义的控制字符出错时，指向该控制字符本身。
///
/// 说明：高位代理项无法与紧随其后的低位代理项配对时，
/// 报错位置取高位代理项转义序列开头的反斜杠（即问题序列的起始处）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnescapeError {
    pub position: usize,
}

impl fmt::Display for UnescapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid escape sequence at byte offset {}",
            self.position
        )
    }
}

impl Error for UnescapeError {}

const HEX_DIGITS: [u8; 16] = *b"0123456789abcdef";

/// 按 JSON 规则转义字符串。
///
/// * `"` → `\"`，`\` → `\\`
/// * 换行 / 回车 / 制表 / U+0008 / U+000C → `\n` `\r` `\t` `\b` `\f`
/// * 其余 `U+0000..=U+001F` → `\u00xx`（4 位小写十六进制）
/// * 其它字符（含 `/`、U+007F、非 ASCII）原样输出
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                out.push_str("\\u");
                let v = c as u32;
                for &shift in &[12u32, 8, 4, 0] {
                    out.push(HEX_DIGITS[((v >> shift) & 0x0f) as usize] as char);
                }
            }
            c => out.push(c),
        }
    }
    out
}

/// 反转义 JSON 字符串内容（不含外层引号）。
///
/// 支持 `\"` `\\` `\/` `\b` `\f` `\n` `\r` `\t` 与 `\uXXXX`（十六进制大小写皆可），
/// 代理对会被合并为单个字符。非法输入返回 [`UnescapeError`]，不 panic。
pub fn unescape(s: &str) -> Result<String, UnescapeError> {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0usize;

    while i < bytes.len() {
        let b = bytes[i];

        if b == b'\\' {
            let start = i; // 出错转义序列开头反斜杠的位置
            i += 1;
            if i >= bytes.len() {
                // 字符串末尾只有一个反斜杠
                return Err(UnescapeError { position: start });
            }
            let e = bytes[i];
            i += 1;
            match e {
                b'"' => out.push('"'),
                b'\\' => out.push('\\'),
                b'/' => out.push('/'),
                b'b' => out.push('\u{0008}'),
                b'f' => out.push('\u{000c}'),
                b'n' => out.push('\n'),
                b'r' => out.push('\r'),
                b't' => out.push('\t'),
                b'u' => {
                    let hi = match parse_hex4(bytes, i) {
                        Some(v) => v,
                        // `\u` 后不足 4 位或含非十六进制字符
                        None => return Err(UnescapeError { position: start }),
                    };
                    i += 4;

                    let cp = if is_high_surrogate(hi) {
                        // 高位代理项必须紧跟一个低位代理项转义序列
                        match parse_low_surrogate_escape(bytes, i) {
                            Some(lo) => {
                                i += 6;
                                0x1_0000 + (((hi as u32) - 0xD800) << 10) + ((lo as u32) - 0xDC00)
                            }
                            // 单独的高位代理项
                            None => return Err(UnescapeError { position: start }),
                        }
                    } else if is_low_surrogate(hi) {
                        // 单独的低位代理项
                        return Err(UnescapeError { position: start });
                    } else {
                        hi as u32
                    };

                    match char::from_u32(cp) {
                        Some(c) => out.push(c),
                        // 理论上不可达：上述分支已排除代理区
                        None => return Err(UnescapeError { position: start }),
                    }
                }
                // 非法转义（如 `\q`、`\U`）
                _ => return Err(UnescapeError { position: start }),
            }
        } else if b < 0x20 {
            // 未转义的控制字符 U+0000..=U+001F
            return Err(UnescapeError { position: i });
        } else {
            // 原样复制一个完整的 UTF-8 字符（i 恒为字符边界）
            let rest = match s.get(i..) {
                Some(r) => r,
                None => return Err(UnescapeError { position: i }),
            };
            let c = match rest.chars().next() {
                Some(c) => c,
                None => return Err(UnescapeError { position: i }),
            };
            out.push(c);
            i += c.len_utf8();
        }
    }

    Ok(out)
}

fn hex_val(b: u8) -> Option<u32> {
    match b {
        b'0'..=b'9' => Some((b - b'0') as u32),
        b'a'..=b'f' => Some((b - b'a' + 10) as u32),
        b'A'..=b'F' => Some((b - b'A' + 10) as u32),
        _ => None,
    }
}

/// 解析从 `start` 开始的 4 位十六进制数；越界或非法字符返回 `None`。
fn parse_hex4(bytes: &[u8], start: usize) -> Option<u16> {
    if start.checked_add(4).map_or(true, |end| end > bytes.len()) {
        return None;
    }
    let mut v: u32 = 0;
    for k in 0..4 {
        v = (v << 4) | hex_val(bytes[start + k])?;
    }
    Some(v as u16)
}

/// 在 `at` 处解析形如 `\uXXXX` 的低位代理项转义序列。
fn parse_low_surrogate_escape(bytes: &[u8], at: usize) -> Option<u16> {
    if at.checked_add(6).map_or(true, |end| end > bytes.len()) {
        return None;
    }
    if bytes[at] != b'\\' || bytes[at + 1] != b'u' {
        return None;
    }
    let v = parse_hex4(bytes, at + 2)?;
    if is_low_surrogate(v) {
        Some(v)
    } else {
        None
    }
}

fn is_high_surrogate(v: u16) -> bool {
    (0xD800..=0xDBFF).contains(&v)
}

fn is_low_surrogate(v: u16) -> bool {
    (0xDC00..=0xDFFF).contains(&v)
}
