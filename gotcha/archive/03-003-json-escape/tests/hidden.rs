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
