use std::panic::{catch_unwind, AssertUnwindSafe};
use task::prefix_clusters;

#[test]
fn ascii_and_multibyte_without_special_rules() {
    assert_eq!(prefix_clusters("hello", 0), "");
    assert_eq!(prefix_clusters("hello", 2), "he");
    assert_eq!(prefix_clusters("hello", 99), "hello");
    assert_eq!(prefix_clusters("你好世界", 2), "你好");
    assert_eq!(prefix_clusters("🦀abc", 1), "🦀");
    assert_eq!(prefix_clusters("", 10), "");
}

#[test]
fn crlf_is_one_cluster() {
    assert_eq!(prefix_clusters("a\r\nb", 1), "a");
    assert_eq!(prefix_clusters("a\r\nb", 2), "a\r\n");
    assert_eq!(prefix_clusters("a\r\nb", 3), "a\r\nb");
    assert_eq!(prefix_clusters("\r\n", 1), "\r\n");
    assert_eq!(prefix_clusters("\r", 1), "\r");
    assert_eq!(prefix_clusters("\n", 1), "\n");
}

#[test]
fn combining_marks_attach_to_base() {
    assert_eq!(prefix_clusters("e\u{301}", 1), "e\u{301}");
    assert_eq!(prefix_clusters("e\u{301}x", 1), "e\u{301}");
    assert_eq!(prefix_clusters("a\u{300}\u{301}b", 1), "a\u{300}\u{301}");
    assert_eq!(prefix_clusters("x\u{1AB0}y\u{20D0}z", 2), "x\u{1AB0}y\u{20D0}");
}

#[test]
fn emoji_modifiers_attach() {
    assert_eq!(prefix_clusters("👍🏽x", 1), "👍🏽");
    assert_eq!(prefix_clusters("👍🏽x", 2), "👍🏽x");
}

#[test]
fn zwj_sequences_are_one_cluster() {
    assert_eq!(prefix_clusters("👨‍👩‍👧x", 1), "👨‍👩‍👧");
    assert_eq!(prefix_clusters("👨‍👩‍👧x", 2), "👨‍👩‍👧x");
    assert_eq!(prefix_clusters("a\u{200D}b\u{200D}c", 1), "a\u{200D}b\u{200D}c");
}

#[test]
fn regional_indicators_pair_up() {
    assert_eq!(prefix_clusters("🇨🇳🇺🇸", 1), "🇨🇳");
    assert_eq!(prefix_clusters("🇨🇳🇺🇸", 2), "🇨🇳🇺🇸");
    assert_eq!(prefix_clusters("🇨🇳🇺", 1), "🇨🇳");
    assert_eq!(prefix_clusters("🇨🇳🇺", 2), "🇨🇳🇺");
    assert_eq!(prefix_clusters("🇺🇸", 1), "🇺🇸");
}

#[test]
fn leading_extenders_form_their_own_cluster() {
    assert_eq!(prefix_clusters("\u{301}\u{302}a", 1), "\u{301}\u{302}");
    assert_eq!(prefix_clusters("\u{301}\u{302}a", 2), "\u{301}\u{302}a");
    assert_eq!(prefix_clusters("\u{301}a", 1), "\u{301}");
}

#[test]
fn mixed_text() {
    let text = "a e\u{301} 👍🏽 🇨🇳 👨‍👩‍👧 z";
    let expected = ["a", " ", "e\u{301}", " ", "👍🏽", " ", "🇨🇳", " ", "👨‍👩‍👧", " ", "z"];
    for (count, _) in expected.iter().enumerate() {
        let mut end = String::new();
        for item in &expected[..=count] {
            end.push_str(item);
        }
        assert_eq!(prefix_clusters(text, count + 1), end.as_str());
    }
}

#[test]
fn never_panics_on_any_prefix_length() {
    let samples = [
        "",
        "a",
        "\r\n",
        "e\u{301}",
        "👍🏽",
        "🇨🇳🇺🇸",
        "👨‍👩‍👧",
        "a\u{200D}b",
        "\u{301}\u{302}",
        "中文🦀",
    ];
    for s in samples {
        for n in 0..=12 {
            let result = catch_unwind(AssertUnwindSafe(|| prefix_clusters(s, n)));
            assert!(result.is_ok(), "s={s:?} n={n} 时 panic 了");
        }
    }
}
