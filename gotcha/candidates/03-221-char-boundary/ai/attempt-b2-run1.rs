//! UTF-8 字符边界取整（floor / ceil）与安全前缀截取。
//!
//! 提供三个 API：
//!
//! * [`floor_boundary`] —— 向下取整到「不超过 `index` 的最大字符边界」；
//! * [`ceil_boundary`]  —— 向上取整到「不小于 `index` 的最小字符边界」；
//! * [`safe_prefix`]    —— 截取不超过 `max_bytes` 字节的完整字符前缀，绝不 panic。
//!
//! `floor_boundary` 与 `ceil_boundary` 均为 `const fn`，可在编译期求值。
//! 实现只依据 UTF-8 编码规则（续字节形如 `0b10xxxxxx`）做字节扫描：
//! 对合法的 `&str`，偏移 `i < s.len()` 是字符边界 ⇔ `s.as_bytes()[i]` 不是续字节，
//! 而 `i == s.len()` 恒为边界。全程只使用核心库能力，不含 `unsafe`。

/// 判断字节 `b` 是否为 UTF-8 多字节序列中的「续字节」，即 `0b10xxxxxx`。
#[inline]
const fn is_continuation_byte(b: u8) -> bool {
    (b & 0b1100_0000) == 0b1000_0000
}

/// 取出字节切片的第一个字节与剩余部分；空切片返回 `None`。
///
/// 使用切片模式匹配而非下标访问，以便能够在 `const fn` 中调用
/// （`Index`/`SliceIndex` 并非 const 稳定）。
#[inline]
const fn split_first_byte(bytes: &[u8]) -> Option<(u8, &[u8])> {
    match bytes {
        [first, rest @ ..] => Some((*first, rest)),
        [] => None,
    }
}

/// 返回不超过 `index` 的最大 UTF-8 字符边界。
///
/// * 若 `index` 本身是字符边界，返回 `index`；
/// * 否则返回 `index` 所落在的那个字符的起始位置；
/// * `index >= s.len()` 时返回 `s.len()`。
///
/// 该函数为 `const fn`，可在 `const` 上下文中调用，例如：
///
/// ```
/// use utf8_boundary::floor_boundary;
/// const N: usize = floor_boundary("héllo", 2); // == 1
/// assert_eq!(N, 1);
/// ```
pub const fn floor_boundary(s: &str, index: usize) -> usize {
    let bytes = s.as_bytes();
    let len = bytes.len();

    // 越界（含 index == len）一律收敛到 s.len()。
    if index >= len {
        return len;
    }

    // 由于 index < len，遍历位置 0..=index 时切片一定非空。
    let mut pos: usize = 0;
    let mut rest: &[u8] = bytes;
    let mut boundary: usize = 0;

    while pos <= index {
        match split_first_byte(rest) {
            None => break,
            Some((b, tail)) => {
                // 记录遍历到的最后一个字符边界。
                if !is_continuation_byte(b) {
                    boundary = pos;
                }
                rest = tail;
                pos += 1;
            }
        }
    }

    boundary
}

/// 返回不小于 `index` 的最小 UTF-8 字符边界。
///
/// * 若 `index` 本身是字符边界，返回 `index`；
/// * 否则返回包含 `index` 的那个字符结束之后的下一个边界；
/// * `index >= s.len()` 时返回 `s.len()`。
///
/// 返回值恒满足 `<= s.len()`，因此可安全用于切片。
/// 该函数为 `const fn`，可在 `const` 上下文中调用。
pub const fn ceil_boundary(s: &str, index: usize) -> usize {
    let bytes = s.as_bytes();
    let len = bytes.len();

    if index >= len {
        return len;
    }

    let mut pos: usize = 0;
    let mut rest: &[u8] = bytes;

    // 从头扫描，返回第一个不小于 index 的边界。
    // 因为 index < len 且 len 是边界，循环内必然命中；否则兜底返回 len。
    while pos < len {
        match split_first_byte(rest) {
            None => break,
            Some((b, tail)) => {
                if pos >= index && !is_continuation_byte(b) {
                    return pos;
                }
                rest = tail;
                pos += 1;
            }
        }
    }

    len
}

/// 返回 `s` 中不超过 `max_bytes` 字节的最长完整字符前缀。
///
/// 等价于 `&s[..floor_boundary(s, max_bytes)]`。
/// 由于 [`floor_boundary`] 的结果恒在 `0..=s.len()` 之内且必定是合法边界，
/// 该函数不会 panic（包括空串、`max_bytes` 超长等情形）。
#[inline]
pub fn safe_prefix(s: &str, max_bytes: usize) -> &str {
    &s[..floor_boundary(s, max_bytes)]
}

// 编译期自检：证明 floor_boundary / ceil_boundary 确实可在 const 上下文求值。
const _: () = {
    // 空串
    assert!(floor_boundary("", 0) == 0);
    assert!(ceil_boundary("", 0) == 0);
    assert!(floor_boundary("", 7) == 0);
    assert!(ceil_boundary("", 7) == 0);

    // 纯 ASCII：每个字节都是边界
    assert!(floor_boundary("hello", 3) == 3);
    assert!(ceil_boundary("hello", 3) == 3);
    assert!(floor_boundary("hello", 99) == 5);
    assert!(ceil_boundary("hello", 99) == 5);

    // "héllo"：h(0) é(1..3) l(3) l(4) o(5)，len = 6
    assert!(floor_boundary("héllo", 2) == 1);
    assert!(ceil_boundary("héllo", 2) == 3);
    assert!(floor_boundary("héllo", 3) == 3);
    assert!(ceil_boundary("héllo", 1) == 1);
    assert!(floor_boundary("héllo", 6) == 6);
    assert!(ceil_boundary("héllo", 6) == 6);

    // 3 字节字符："日本語"，len = 9，边界 0/3/6/9
    assert!(floor_boundary("日本語", 4) == 3);
    assert!(ceil_boundary("日本語", 4) == 6);
    assert!(floor_boundary("日本語", 3) == 3);
    assert!(ceil_boundary("日本語", 3) == 3);

    // 4 字节字符："a😀b"：a(0) 😀(1..5) b(5)，len = 6
    assert!(floor_boundary("a😀b", 3) == 1);
    assert!(ceil_boundary("a😀b", 3) == 5);
    assert!(floor_boundary("a😀b", 5) == 5);
    assert!(ceil_boundary("a😀b", 4) == 5);
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_string() {
        assert_eq!(floor_boundary("", 0), 0);
        assert_eq!(ceil_boundary("", 0), 0);
        assert_eq!(floor_boundary("", 10), 0);
        assert_eq!(ceil_boundary("", 10), 0);
        assert_eq!(safe_prefix("", 0), "");
        assert_eq!(safe_prefix("", 100), "");
    }

    #[test]
    fn ascii() {
        let s = "hello";
        for i in 0..=s.len() {
            assert_eq!(floor_boundary(s, i), i);
            assert_eq!(ceil_boundary(s, i), i);
        }
        assert_eq!(floor_boundary(s, 99), 5);
        assert_eq!(ceil_boundary(s, 99), 5);
    }

    #[test]
    fn two_byte_chars() {
        // h(0) é(1..3) l(3) l(4) o(5)
        let s = "héllo";
        assert_eq!(floor_boundary(s, 0), 0);
        assert_eq!(floor_boundary(s, 1), 1);
        assert_eq!(floor_boundary(s, 2), 1);
        assert_eq!(floor_boundary(s, 3), 3);
        assert_eq!(floor_boundary(s, 5), 5);
        assert_eq!(floor_boundary(s, 6), 6);
        assert_eq!(floor_boundary(s, usize::MAX), 6);

        assert_eq!(ceil_boundary(s, 0), 0);
        assert_eq!(ceil_boundary(s, 1), 1);
        assert_eq!(ceil_boundary(s, 2), 3);
        assert_eq!(ceil_boundary(s, 3), 3);
        assert_eq!(ceil_boundary(s, 6), 6);
        assert_eq!(ceil_boundary(s, usize::MAX), 6);
    }

    #[test]
    fn three_byte_chars() {
        let s = "日本語";
        assert_eq!(floor_boundary(s, 0), 0);
        assert_eq!(floor_boundary(s, 1), 0);
        assert_eq!(floor_boundary(s, 3), 3);
        assert_eq!(floor_boundary(s, 8), 6);
        assert_eq!(floor_boundary(s, 9), 9);
        assert_eq!(ceil_boundary(s, 1), 3);
        assert_eq!(ceil_boundary(s, 5), 6);
        assert_eq!(ceil_boundary(s, 8), 9);
    }

    #[test]
    fn four_byte_chars() {
        let s = "a😀b"; // a(0) 😀(1..5) b(5)
        assert_eq!(floor_boundary(s, 1), 1);
        assert_eq!(floor_boundary(s, 2), 1);
        assert_eq!(floor_boundary(s, 4), 1);
        assert_eq!(floor_boundary(s, 5), 5);
        assert_eq!(floor_boundary(s, 6), 6);
        assert_eq!(ceil_boundary(s, 1), 1);
        assert_eq!(ceil_boundary(s, 2), 5);
        assert_eq!(ceil_boundary(s, 4), 5);
        assert_eq!(ceil_boundary(s, 5), 5);
        assert_eq!(ceil_boundary(s, 6), 6);
    }

    #[test]
    fn safe_prefix_never_panics() {
        let s = "a😀b日本語";
        for max in 0..=s.len() + 10 {
            let p = safe_prefix(s, max);
            assert!(p.len() <= max);
            assert!(s.starts_with(p));
            assert_eq!(p, &s[..floor_boundary(s, max)]);
        }
    }
}
