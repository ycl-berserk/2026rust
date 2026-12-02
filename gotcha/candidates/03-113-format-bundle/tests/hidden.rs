
mod money_tests {
use task::Money;

#[test]
fn basic_amounts() {
    assert_eq!(format!("{}", Money::new(123)), "1.23");
    assert_eq!(format!("{}", Money::new(5)), "0.05");
    assert_eq!(format!("{}", Money::new(100)), "1.00");
    assert_eq!(format!("{}", Money::new(0)), "0.00");
    assert_eq!(format!("{}", Money::new(9)), "0.09");
    assert_eq!(format!("{}", Money::new(999)), "9.99");
}

#[test]
fn negative_amounts() {
    assert_eq!(format!("{}", Money::new(-5)), "-0.05");
    assert_eq!(format!("{}", Money::new(-123)), "-1.23");
    assert_eq!(format!("{}", Money::new(-100)), "-1.00");
}

#[test]
fn minimum_i64_does_not_overflow() {
    assert_eq!(
        format!("{}", Money::new(i64::MIN)),
        "-92,233,720,368,547,758.08"
    );
}

#[test]
fn width_and_alignment() {
    assert_eq!(format!("{:>8}", Money::new(123)), "    1.23");
    assert_eq!(format!("{:<8}", Money::new(123)), "1.23    ");
    assert_eq!(format!("{:^8}", Money::new(123)), "  1.23  ");
    assert_eq!(format!("{:^9}", Money::new(123)), "  1.23   ");
    assert_eq!(format!("{:>10}", Money::new(-123)), "     -1.23");
}

#[test]
fn fill_character() {
    assert_eq!(format!("{:*>8}", Money::new(123)), "****1.23");
    assert_eq!(format!("{:*<8}", Money::new(123)), "1.23****");
    assert_eq!(format!("{:*^8}", Money::new(123)), "**1.23**");
}

#[test]
fn sign_plus() {
    assert_eq!(format!("{:+}", Money::new(123)), "+1.23");
    assert_eq!(format!("{:+}", Money::new(0)), "+0.00");
    assert_eq!(format!("{:+}", Money::new(-123)), "-1.23");
}

#[test]
fn sign_plus_with_width() {
    assert_eq!(format!("{:+>8}", Money::new(123)), "++++1.23");
    assert_eq!(format!("{:>8}", Money::new(123)), "    1.23");
}

#[test]
fn cents_accessor() {
    assert_eq!(Money::new(42).cents(), 42);
    assert_eq!(Money::new(i64::MIN).cents(), i64::MIN);
}

#[test]
fn groups_thousands_with_commas() {
    assert_eq!(format!("{}", Money::new(100000)), "1,000.00");
    assert_eq!(format!("{}", Money::new(123456789)), "1,234,567.89");
    assert_eq!(format!("{}", Money::new(-123456789)), "-1,234,567.89");
    assert_eq!(format!("{}", Money::new(999999999)), "9,999,999.99");
}

#[test]
fn zero_fill_is_sign_aware() {
    assert_eq!(format!("{:08}", Money::new(123)), "00001.23");
    assert_eq!(format!("{:08}", Money::new(-123)), "-0001.23");
    assert_eq!(format!("{:09}", Money::new(1234)), "000012.34");
    assert_eq!(format!("{:08}", Money::new(0)), "00000.00");
}

#[test]
fn zero_fill_with_grouping() {
    assert_eq!(format!("{:015}", Money::new(123456789)), "0001,234,567.89");
    assert_eq!(format!("{:016}", Money::new(-123456789)), "-0001,234,567.89");
}

}

mod json_escape_tests {
use task::{escape, unescape, UnescapeError};

#[test]
fn escape_plain_text() {
    assert_eq!(escape(""), "");
    assert_eq!(escape("abc"), "abc");
    assert_eq!(escape("/"), "/");
    assert_eq!(escape("你好🦀"), "你好🦀");
    assert_eq!(escape("\u{7F}"), "\u{7F}");
}

#[test]
fn escape_special_characters() {
    assert_eq!(escape("\""), "\\\"");
    assert_eq!(escape("\\"), "\\\\");
    assert_eq!(escape("\n"), "\\n");
    assert_eq!(escape("\r"), "\\r");
    assert_eq!(escape("\t"), "\\t");
    assert_eq!(escape("\u{08}"), "\\b");
    assert_eq!(escape("\u{0C}"), "\\f");
}

#[test]
fn escape_other_controls_as_lowercase_u00xx() {
    assert_eq!(escape("\u{00}"), "\\u0000");
    assert_eq!(escape("\u{01}"), "\\u0001");
    assert_eq!(escape("\u{0B}"), "\\u000b");
    assert_eq!(escape("\u{1F}"), "\\u001f");
}

#[test]
fn unescape_simple_escapes() {
    assert_eq!(unescape("\\\"").unwrap(), "\"");
    assert_eq!(unescape("\\\\").unwrap(), "\\");
    assert_eq!(unescape("\\/").unwrap(), "/");
    assert_eq!(unescape("\\b").unwrap(), "\u{08}");
    assert_eq!(unescape("\\f").unwrap(), "\u{0C}");
    assert_eq!(unescape("\\n").unwrap(), "\n");
    assert_eq!(unescape("\\r").unwrap(), "\r");
    assert_eq!(unescape("\\t").unwrap(), "\t");
}

#[test]
fn unescape_unicode_escapes() {
    assert_eq!(unescape("\\u0041").unwrap(), "A");
    assert_eq!(unescape("\\u00e9").unwrap(), "é");
    assert_eq!(unescape("\\u4F60\\u597D").unwrap(), "你好");
    assert_eq!(unescape("\\uD83D\\uDE00").unwrap(), "😀");
    assert_eq!(unescape("\\uD83D\\uDE00x").unwrap(), "😀x");
}

#[test]
fn unescape_reports_bad_escapes_at_backslash_offset() {
    assert_eq!(unescape("\\q"), Err(UnescapeError { position: 0 }));
    assert_eq!(unescape("ab\\q"), Err(UnescapeError { position: 2 }));
    assert_eq!(
        unescape("你\\q"),
        Err(UnescapeError { position: 3 }),
        "position 必须是字节偏移"
    );
    assert_eq!(unescape("\\"), Err(UnescapeError { position: 0 }));
    assert_eq!(unescape("ab\\"), Err(UnescapeError { position: 2 }));
}

#[test]
fn unescape_reports_incomplete_or_bad_unicode() {
    assert_eq!(unescape("\\u"), Err(UnescapeError { position: 0 }));
    assert_eq!(unescape("\\u1"), Err(UnescapeError { position: 0 }));
    assert_eq!(unescape("\\u12"), Err(UnescapeError { position: 0 }));
    assert_eq!(unescape("\\u123"), Err(UnescapeError { position: 0 }));
    assert_eq!(unescape("\\u12G4"), Err(UnescapeError { position: 0 }));
    assert_eq!(unescape("a\\u12"), Err(UnescapeError { position: 1 }));
}

#[test]
fn unescape_reports_lone_surrogates() {
    assert_eq!(unescape("\\uD800"), Err(UnescapeError { position: 0 }));
    assert_eq!(unescape("\\uDBFF"), Err(UnescapeError { position: 0 }));
    assert_eq!(unescape("\\uDC00"), Err(UnescapeError { position: 0 }));
    assert_eq!(unescape("\\uDFFF"), Err(UnescapeError { position: 0 }));
    assert_eq!(
        unescape("\\uD800\\u0041"),
        Err(UnescapeError { position: 0 })
    );
    assert_eq!(
        unescape("xx\\uD800\\u0041"),
        Err(UnescapeError { position: 2 })
    );
}

#[test]
fn unescape_rejects_raw_control_characters() {
    assert_eq!(
        unescape("a\u{01}b"),
        Err(UnescapeError { position: 1 })
    );
    assert_eq!(
        unescape("你好\n"),
        Err(UnescapeError { position: 6 })
    );
}

#[test]
fn round_trip() {
    let samples = [
        "",
        "plain",
        "quote\" backslash\\ slash/",
        "line\nbreak\r\ttab",
        "\u{00}\u{01}\u{08}\u{0B}\u{0C}\u{1F}\u{7F}",
        "中文🦀😀",
    ];
    for sample in samples {
        let escaped = escape(sample);
        assert_eq!(unescape(&escaped).unwrap(), sample, "escaped={escaped:?}");
    }
}

}

mod grapheme_tests {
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

}
