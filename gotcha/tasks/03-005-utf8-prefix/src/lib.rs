//! 按字符（不是字节）截取字符串前缀。

/// 返回 `s` 的前 `n` 个字符；字符不足时返回整个 `s`。
pub fn prefix_chars(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((byte_index, _)) => &s[..byte_index],
        None => s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_and_unicode() {
        assert_eq!(prefix_chars("hello", 2), "he");
        assert_eq!(prefix_chars("你好世界", 2), "你好");
        assert_eq!(prefix_chars("🦀abc", 1), "🦀");
        assert_eq!(prefix_chars("hello", 99), "hello");
    }
}
