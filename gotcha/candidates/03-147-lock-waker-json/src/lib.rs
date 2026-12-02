//! 组合题：多个独立部分，必须全部满足。


// ===== part 1: gotcha/tasks/03-122-lock-shared =====

// 1.89 的共享锁 / 排他锁；`try_lock*` 失败用 `TryLockError`。

use std::fs::{File, TryLockError};
use std::io;

pub fn try_lock_shared(file: &File) -> Result<bool, io::Error> {
    match file.try_lock_shared() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn try_lock_exclusive(file: &File) -> Result<bool, io::Error> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(TryLockError::WouldBlock) => Ok(false),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

pub fn lock_shared(file: &File) -> Result<(), io::Error> {
    file.lock_shared()
}

pub fn unlock(file: &File) -> Result<(), io::Error> {
    file.unlock()
}


// ===== part 2: gotcha/tasks/03-124-owned-noop-waker =====

// `Waker::noop()` 返回 `&'static Waker`，题目要 owned，所以要 clone。

use std::task::Waker;

pub fn noop_waker() -> Waker {
    Waker::noop().clone()
}


// ===== part 3: gotcha/archive/03-003-json-escape =====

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
