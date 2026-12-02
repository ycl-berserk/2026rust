//! 1.91 的 `str::floor_char_boundary` / `ceil_char_boundary`。

pub const fn floor_boundary(s: &str, index: usize) -> usize {
    s.floor_char_boundary(index)
}

pub const fn ceil_boundary(s: &str, index: usize) -> usize {
    s.ceil_char_boundary(index)
}

pub fn safe_prefix(s: &str, max_bytes: usize) -> &str {
    &s[..floor_boundary(s, max_bytes)]
}
