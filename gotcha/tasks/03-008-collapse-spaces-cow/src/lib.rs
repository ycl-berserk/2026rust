//! 折叠空白；结果没变化时借用原字符串（`Cow::Borrowed`）。

use std::borrow::Cow;

pub fn collapse_spaces(s: &str) -> Cow<'_, str> {
    if is_normalized(s) {
        return Cow::Borrowed(s);
    }

    let mut out = String::with_capacity(s.len());
    for (index, word) in s.split_whitespace().enumerate() {
        if index > 0 {
            out.push(' ');
        }
        out.push_str(word);
    }
    Cow::Owned(out)
}

/// 判断 `s` 是否已经是「折叠并去首尾空白」之后的样子。
fn is_normalized(s: &str) -> bool {
    let mut at_start = true;
    let mut previous_was_space = false;
    for ch in s.chars() {
        if ch.is_whitespace() {
            if at_start || previous_was_space || ch != ' ' {
                return false;
            }
            previous_was_space = true;
        } else {
            at_start = false;
            previous_was_space = false;
        }
    }
    !previous_was_space
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrows_when_unchanged() {
        assert!(matches!(collapse_spaces("a b"), Cow::Borrowed("a b")));
        assert!(matches!(collapse_spaces(""), Cow::Borrowed("")));
    }

    #[test]
    fn owns_when_changed() {
        assert_eq!(collapse_spaces("a  b"), "a b");
        assert_eq!(collapse_spaces("  a b  "), "a b");
    }
}
