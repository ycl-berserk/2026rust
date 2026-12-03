//! Zero-allocation formatting helpers built on `core::fmt::NumBuffer` and
//! `std::fmt::FromFn`.
//!
//! * [`make_display`] — wraps a closure in a `FromFn`, which implements **both**
//!   `Display` and `Debug` by delegating to that closure.
//! * [`format_i128`] — writes the base-10 representation of an `i128` into a
//!   stack buffer and returns it as a `&str`; no heap allocation at all.
//!
//! Everything below is pure `std`, safe Rust only.

use core::fmt::NumBuffer;
use std::fmt::{self, Formatter, FromFn};

/// Wraps `f` in a [`FromFn`], a transparent wrapper type whose
/// [`fmt::Display`] **and** [`fmt::Debug`] implementations both forward to `f`.
///
/// Nothing is formatted eagerly: the closure is called each time the returned
/// value is printed, so no `String`, no buffer and no allocation is involved.
///
/// `std::fmt::FromFn` mirrors `std::iter::FromFn`, so its safe constructor is
/// `std::fmt::from_fn` (equivalent to `FromFn(f)`).
#[inline]
pub fn make_display<F>(f: F) -> FromFn<F>
where
    F: Fn(&mut Formatter<'_>) -> fmt::Result,
{
    fmt::from_fn(f)
}

/// Number of bytes needed for the base-10 representation of *any* `i128`:
/// 39 digits (`i128::MAX`) plus a sign, i.e. 40 bytes for `i128::MIN`.
const I128_DEC_LEN: usize = 40;

/// Formats `n` in base 10 into the stack buffer `buf` and returns the formatted
/// slice `&'a str` borrowed from the buffer — zero heap allocations.
///
/// Correct for every `i128`, including `0`, negative numbers, `i128::MIN` and
/// `i128::MAX`.
///
/// `core::fmt::NumBuffer<T>` owns scratch storage sized for the decimal form of
/// `T`; in 1.98 it exposes that storage safely as `&mut [u8]`, which is all
/// that is needed here.
#[inline]
pub fn format_i128<'a>(n: i128, buf: &'a mut NumBuffer<i128>) -> &'a str {
    // `i128::MIN.unsigned_abs()` == 1 << 127.  Negating `i128::MIN` would
    // overflow (panic in debug, wrap in release), so the magnitude is taken as
    // `u128` first — this is exact for every `i128`.
    let negative = n < 0;
    let mut mag = n.unsigned_abs();

    let bytes: &'a mut [u8] = buf.as_mut_bytes();
    debug_assert!(bytes.len() >= I128_DEC_LEN, "NumBuffer<i128> must hold 40 bytes");

    // Emit the digits right to left: no need to know the length up front and
    // therefore no intermediate buffer / `String`.
    let mut pos = bytes.len();
    loop {
        pos -= 1;
        // `mag % 10` is 0..=9, so `b'0' + digit` is an ASCII digit.
        bytes[pos] = b'0' + (mag % 10) as u8;
        mag /= 10;
        if mag == 0 {
            break;
        }
    }
    if negative {
        pos -= 1;
        bytes[pos] = b'-';
    }

    // `bytes.len() >= 40` and at most 39 digits + 1 sign were written, so
    // `pos` never underflows.  The written range contains only ASCII.
    core::str::from_utf8(&bytes[pos..]).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write;

    #[test]
    fn wrapper_is_both_display_and_debug() {
        let x = 7;
        let d = make_display(move |f: &mut Formatter<'_>| write!(f, "<{x}>"));

        assert_eq!(d.to_string(), "<7>"); // Display
        assert_eq!(format!("{d}"), "<7>");
        assert_eq!(format!("{d:?}"), "<7>"); // Debug
        assert_eq!(format!("{d:#?}"), "<7>"); // Debug alternate
    }

    #[test]
    fn integer_edge_cases() {
        let cases: &[(i128, &str)] = &[
            (0, "0"),
            (1, "1"),
            (-1, "-1"),
            (9, "9"),
            (-10, "-10"),
            (i128::MAX, "170141183460469231731687303715884105727"),
            (i128::MIN, "-170141183460469231731687303715884105728"),
        ];

        for &(n, expected) in cases {
            let mut buf = NumBuffer::new();
            assert_eq!(format_i128(n, &mut buf), expected);
        }
    }

    #[test]
    fn agrees_with_display_for_many_values() {
        let mut values: Vec<i128> = vec![
            0,
            1,
            -1,
            i128::MAX,
            i128::MIN,
            i128::MAX / 10,
            i128::MIN / 10,
        ];
        values.extend(-1000i128..=1000);

        for n in values {
            let mut buf = NumBuffer::new();
            assert_eq!(format_i128(n, &mut buf), n.to_string());
        }
    }
}
