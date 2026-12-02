//! JSON 字符串转义与反转义。
//!
//! - [`escape`]：把字符串转义成 JSON 字符串内容（不含外层引号）。
//! - [`unescape`]：把 JSON 字符串内容反转义回原始字符串。

use std::fmt;

/// 反转义失败时的错误。
///
/// `position` 为 0-based 字节偏移：对非法转义序列是该序列开头反斜杠的偏移，
/// 对未转义的控制字符是该字符本身的偏移。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnescapeError {
    pub position: usize,
}

impl fmt::Display for UnescapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid JSON escape sequence at byte offset {}",
            self.position
        )
    }
}

impl std::error::Error for UnescapeError {}

/// 按 JSON 规则转义字符串内容。
///
/// 只转义 `"`、`\`、控制字符 `U+0000..=U+001F`；其余字符（含 `/`、`U+007F`、
/// 非 ASCII 字符）原样输出。控制字符优先使用 `\b \f \n \r \t`，
/// 其余以 `\u00xx`（4 位小写十六进制）输出。
pub fn escape(s: &str) -> String {
    use std::fmt::Write as _;

    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                // 固定 4 位小写十六进制
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

/// 按 JSON 规则反转义字符串内容。
///
/// 支持 `\" \\ \/ \b \f \n \r \t` 以及 `\uXXXX`（含代理对合并）。
/// 非法转义、不完整的 `\uXXXX`、孤立代理项、末尾孤立反斜杠、
/// 未转义的 `U+0000..=U+001F` 控制字符都会返回 [`UnescapeError`]。
pub fn unescape(s: &str) -> Result<String, UnescapeError> {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0usize;

    while i < bytes.len() {
        if bytes[i] != b'\\' {
            // s 是合法 UTF-8，且 i 始终位于字符边界上
            let c = match s.get(i..).and_then(|rest| rest.chars().next()) {
                Some(c) => c,
                None => return Err(UnescapeError { position: i }),
            };
            if (c as u32) < 0x20 {
                // 未转义的控制字符
                return Err(UnescapeError { position: i });
            }
            out.push(c);
            i += c.len_utf8();
            continue;
        }

        // bytes[i] == b'\\'：转义序列
        if i + 1 >= bytes.len() {
            // 末尾只有反斜杠
            return Err(UnescapeError { position: i });
        }

        match bytes[i + 1] {
            b'"' => {
                out.push('"');
                i += 2;
            }
            b'\\' => {
                out.push('\\');
                i += 2;
            }
            b'/' => {
                out.push('/');
                i += 2;
            }
            b'b' => {
                out.push('\u{8}');
                i += 2;
            }
            b'f' => {
                out.push('\u{c}');
                i += 2;
            }
            b'n' => {
                out.push('\n');
                i += 2;
            }
            b'r' => {
                out.push('\r');
                i += 2;
            }
            b't' => {
                out.push('\t');
                i += 2;
            }
            b'u' => {
                // \uXXXX
                let (unit, after) =
                    parse_hex4(bytes, i).ok_or(UnescapeError { position: i })?;

                if (0xD800..=0xDBFF).contains(&unit) {
                    // 高位代理项：必须紧跟 \uXXXX 低位代理项
                    if after + 2 > bytes.len()
                        || bytes[after] != b'\\'
                        || bytes[after + 1] != b'u'
                    {
                        return Err(UnescapeError { position: i });
                    }
                    let (low, after2) = parse_hex4(bytes, after)
                        .ok_or(UnescapeError { position: after })?;
                    if !(0xDC00..=0xDFFF).contains(&low) {
                        // 孤立的高位代理项
                        return Err(UnescapeError { position: i });
                    }
                    let cp = 0x10000 + ((unit - 0xD800) << 10) + (low - 0xDC00);
                    match char::from_u32(cp) {
                        Some(c) => out.push(c),
                        None => return Err(UnescapeError { position: i }),
                    }
                    i = after2;
                } else if (0xDC00..=0xDFFF).contains(&unit) {
                    // 孤立的低位代理项
                    return Err(UnescapeError { position: i });
                } else {
                    match char::from_u32(unit) {
                        Some(c) => out.push(c),
                        None => return Err(UnescapeError { position: i }),
                    }
                    i = after;
                }
            }
            _ => {
                // 非法转义，例如 \q
                return Err(UnescapeError { position: i });
            }
        }
    }

    Ok(out)
}

/// 把 ASCII 字节解析为十六进制数值。
fn hex_value(b: u8) -> Option<u32> {
    match b {
        b'0'..=b'9' => Some((b - b'0') as u32),
        b'a'..=b'f' => Some((b - b'a' + 10) as u32),
        b'A'..=b'F' => Some((b - b'A' + 10) as u32),
        _ => None,
    }
}

/// 解析 `escape_start` 处的 `\uXXXX`，返回码元与该序列结束后的字节偏移。
/// `escape_start` 指向反斜杠，且 `bytes[escape_start + 1] == b'u'`。
/// 4 位不足或含非十六进制字符时返回 `None`。
fn parse_hex4(bytes: &[u8], escape_start: usize) -> Option<(u32, usize)> {
    let start = escape_start + 2;
    if start + 4 > bytes.len() {
        return None;
    }
    let mut value = 0u32;
    for k in 0..4 {
        value = (value << 4) | hex_value(bytes[start + k])?;
    }
    Some((value, start + 4))
}
