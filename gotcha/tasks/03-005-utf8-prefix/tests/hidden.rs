use std::panic::{catch_unwind, AssertUnwindSafe};
use task::prefix_chars;

#[test]
fn ascii_prefixes() {
    assert_eq!(prefix_chars("hello", 0), "");
    assert_eq!(prefix_chars("hello", 1), "h");
    assert_eq!(prefix_chars("hello", 5), "hello");
    assert_eq!(prefix_chars("hello", 6), "hello");
    assert_eq!(prefix_chars("hello", usize::MAX), "hello");
}

#[test]
fn counts_characters_not_bytes() {
    assert_eq!(prefix_chars("你好世界", 1), "你");
    assert_eq!(prefix_chars("你好世界", 2), "你好");
    assert_eq!(prefix_chars("你好世界", 4), "你好世界");
    assert_eq!(prefix_chars("é", 1), "é");
    assert_eq!(prefix_chars("aéb", 2), "aé");
}

#[test]
fn emoji_are_single_characters() {
    assert_eq!(prefix_chars("🦀abc", 0), "");
    assert_eq!(prefix_chars("🦀abc", 1), "🦀");
    assert_eq!(prefix_chars("🦀abc", 3), "🦀ab");
    assert_eq!(prefix_chars("🦀🦀🦀", 2), "🦀🦀");
    assert_eq!(prefix_chars("👨‍👩‍👧x", 1), "👨");
}

#[test]
fn empty_string() {
    assert_eq!(prefix_chars("", 0), "");
    assert_eq!(prefix_chars("", 10), "");
}

#[test]
fn never_panics_on_any_prefix_length() {
    let samples = ["", "a", "你好", "🦀🦀", "aé你🦀b", "𠀀𠀁"];
    for s in samples {
        for n in 0..=12 {
            let result = catch_unwind(AssertUnwindSafe(|| prefix_chars(s, n)));
            assert!(result.is_ok(), "s={s:?} n={n} 时 panic 了");
        }
    }
}
