//! 按简化版 grapheme cluster 规则截取前缀。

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crlf_and_combining() {
        assert_eq!(prefix_clusters("a\r\nb", 2), "a\r\n");
        assert_eq!(prefix_clusters("e\u{301}x", 1), "e\u{301}");
    }

    #[test]
    fn zwj_and_flags() {
        assert_eq!(prefix_clusters("👨‍👩‍👧x", 1), "👨‍👩‍👧");
        assert_eq!(prefix_clusters("🇨🇳🇺🇸", 1), "🇨🇳");
    }
}
