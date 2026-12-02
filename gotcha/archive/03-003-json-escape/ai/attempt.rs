//! JSON 字符串转义与反转义（仅标准库，无 `unsafe`）。

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnescapeError {
    pub position: usize, // 0-based 字节偏移
}

/// 按 JSON 字符串转义规则转义 `s`。
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{C}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                out.push_str("\\u00");
                let v = c as u32;
                out.push(HEX[(v >> 4) as usize] as char);
                out.push(HEX[(v & 0xF) as usize] as char);
            }
            c => out.push(c),
        }
    }
    out
}

const HEX: &[u8] = b"0123456789abcdef";

/// 解析 JSON 字符串转义序列；失败时返回出错位置（字节偏移）。
pub fn unescape(s: &str) -> Result<String, UnescapeError> {
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len());
    let mut i = 0usize;

    while i < bytes.len() {
        let b = bytes[i];
        if b == b'\\' {
            // 转义序列必须有后续字符
            let esc = match bytes.get(i + 1) {
                Some(&e) => e,
                None => return Err(UnescapeError { position: i }),
            };
            match esc {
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
                    out.push('\u{C}');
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
                    // \uXXXX 需要 4 位十六进制
                    if i + 6 > bytes.len() {
                        return Err(UnescapeError { position: i });
                    }
                    let hi = match parse_hex4(bytes, i + 2) {
                        Some(v) => v,
                        None => return Err(UnescapeError { position: i }),
                    };

                    if (0xD800..=0xDBFF).contains(&hi) {
                        // 高位代理项：必须紧跟 \uDC00..=\uDFFF
                        let j = i + 6;
                        let followed = j + 6 <= bytes.len()
                            && bytes[j] == b'\\'
                            && bytes[j + 1] == b'u';
                        if !followed {
                            return Err(UnescapeError { position: i });
                        }
                        let lo = match parse_hex4(bytes, j + 2) {
                            Some(v) if (0xDC00..=0xDFFF).contains(&v) => v,
                            _ => return Err(UnescapeError { position: i }),
                        };
                        let cp = 0x1_0000u32
                            + (((hi as u32) - 0xD800) << 10)
                            + ((lo as u32) - 0xDC00);
                        match char::from_u32(cp) {
                            Some(c) => out.push(c),
                            None => return Err(UnescapeError { position: i }),
                        }
                        i = j + 6;
                    } else if (0xDC00..=0xDFFF).contains(&hi) {
                        // 单独的低位代理项
                        return Err(UnescapeError { position: i });
                    } else {
                        match char::from_u32(hi as u32) {
                            Some(c) => out.push(c),
                            None => return Err(UnescapeError { position: i }),
                        }
                        i += 6;
                    }
                }
                _ => return Err(UnescapeError { position: i }),
            }
        } else if b < 0x20 {
            // 未转义的控制字符
            return Err(UnescapeError { position: i });
        } else {
            // 原样复制一个完整的 UTF-8 字符
            let len = match b {
                0x00..=0x7F => 1,
                0xC0..=0xDF => 2,
                0xE0..=0xEF => 3,
                0xF0..=0xF7 => 4,
                _ => return Err(UnescapeError { position: i }),
            };
            if i + len > bytes.len() {
                return Err(UnescapeError { position: i });
            }
            match std::str::from_utf8(&bytes[i..i + len]) {
                Ok(t) => out.push_str(t),
                Err(_) => return Err(UnescapeError { position: i }),
            }
            i += len;
        }
    }

    Ok(out)
}

fn hex_value(b: u8) -> Option<u32> {
    match b {
        b'0'..=b'9' => Some((b - b'0') as u32),
        b'a'..=b'f' => Some((b - b'a' + 10) as u32),
        b'A'..=b'F' => Some((b - b'A' + 10) as u32),
        _ => None,
    }
}

/// 从 `start` 起解析 4 位十六进制（大小写均可）；不足 4 位或含非法字符返回 `None`。
fn parse_hex4(bytes: &[u8], start: usize) -> Option<u16> {
    let mut v: u32 = 0;
    for k in 0..4 {
        let digit = hex_value(*bytes.get(start + k)?)?;
        v = (v << 4) | digit;
    }
    Some(v as u16)
}
