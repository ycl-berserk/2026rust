use task::{ceil_boundary, floor_boundary, safe_prefix};

const F: usize = floor_boundary("é", 1);
const C: usize = ceil_boundary("é", 1);

#[test]
fn const_context() {
    assert_eq!(F, 0);
    assert_eq!(C, 2);
}

#[test]
fn ascii_and_bounds() {
    assert_eq!(floor_boundary("abcdef", 0), 0);
    assert_eq!(floor_boundary("abcdef", 3), 3);
    assert_eq!(floor_boundary("abcdef", 99), 6);
    assert_eq!(ceil_boundary("abcdef", 99), 6);
    assert_eq!(floor_boundary("", 0), 0);
    assert_eq!(ceil_boundary("", 0), 0);
}

#[test]
fn two_byte_char() {
    let s = "é";
    assert_eq!(s.len(), 2);
    assert_eq!(floor_boundary(s, 1), 0);
    assert_eq!(ceil_boundary(s, 1), 2);
    assert_eq!(floor_boundary(s, 2), 2);
    assert_eq!(ceil_boundary(s, 2), 2);
}

#[test]
fn three_and_four_byte_chars() {
    let s = "a€🧪z";
    // a=1, €=3, 🧪=4, z=1
    let boundaries: Vec<usize> = (0..=s.len()).filter(|&i| s.is_char_boundary(i)).collect();
    for i in 0..=s.len() {
        let f = floor_boundary(s, i);
        let c = ceil_boundary(s, i);
        assert!(s.is_char_boundary(f));
        assert!(s.is_char_boundary(c));
        assert!(f <= i.min(s.len()));
        assert!(c >= i.min(s.len()));
        assert!(c <= s.len());
        assert!(boundaries.contains(&f));
        assert!(boundaries.contains(&c));
    }
}

#[test]
fn safe_prefix_never_panics() {
    let s = "aé€🧪z";
    for max in 0..=s.len() + 3 {
        let prefix = safe_prefix(s, max);
        assert!(s.starts_with(prefix));
        assert!(s.is_char_boundary(prefix.len()));
    }
    assert_eq!(safe_prefix("éx", 0), "");
    assert_eq!(safe_prefix("éx", 1), "");
    assert_eq!(safe_prefix("éx", 2), "é");
    assert_eq!(safe_prefix("éx", 99), "éx");
}
