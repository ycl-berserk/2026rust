use std::fs::File;
use std::io;

pub fn try_lock_exclusive(file: &File) -> io::Result<bool> {
    match file.try_lock() {
        Ok(()) => Ok(true),
        Err(std::fs::TryLockError::WouldBlock) => Ok(false),
        Err(std::fs::TryLockError::Error(err)) => Err(err),
    }
}

pub fn lock_exclusive(file: &File) -> io::Result<()> {
    file.lock()
}

pub fn unlock(file: &File) -> io::Result<()> {
    file.unlock()
}

const fn byte_at(bytes: &[u8], index: usize) -> u8 {
    let tail = bytes.split_at(index).1;
    match tail.split_first() {
        Some((b, _rest)) => *b,
        None => 0,
    }
}

const fn is_char_boundary_at(bytes: &[u8], index: usize) -> bool {
    if index == 0 || index >= bytes.len() {
        return true;
    }
    (byte_at(bytes, index) & 0xC0) != 0x80
}

pub const fn floor_boundary(s: &str, index: usize) -> usize {
    let bytes = s.as_bytes();
    let len = bytes.len();
    if index >= len {
        return len;
    }
    let mut i = index;
    while i > 0 && !is_char_boundary_at(bytes, i) {
        i -= 1;
    }
    i
}

pub const fn ceil_boundary(s: &str, index: usize) -> usize {
    let bytes = s.as_bytes();
    let len = bytes.len();
    if index >= len {
        return len;
    }
    let mut i = index;
    while i < len && !is_char_boundary_at(bytes, i) {
        i += 1;
    }
    i
}

pub fn safe_prefix(s: &str, max_bytes: usize) -> &str {
    &s[..floor_boundary(s, max_bytes)]
}
