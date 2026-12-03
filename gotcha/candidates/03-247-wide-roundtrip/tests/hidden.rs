#![cfg(windows)]

use task::roundtrip_wide;

#[test]
fn ascii() {
    let data: Vec<u16> = "hello".encode_utf16().collect();
    assert_eq!(roundtrip_wide(&data), data);
}

#[test]
fn emoji_is_surrogate_pair() {
    let data: Vec<u16> = "a🧪z".encode_utf16().collect();
    assert_eq!(roundtrip_wide(&data), data);
}

#[test]
fn unpaired_surrogates_are_preserved() {
    let data = vec![0xD800, 0x0041, 0xDC00, 0xD800];
    assert_eq!(roundtrip_wide(&data), data);
}

#[test]
fn empty() {
    assert_eq!(roundtrip_wide(&[]), Vec::<u16>::new());
}
