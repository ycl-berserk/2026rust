use core::fmt::NumBuffer;
use std::fmt::{self, Formatter, FromFn};

pub fn make_display<F>(f: F) -> FromFn<F>
where
    F: Fn(&mut Formatter<'_>) -> fmt::Result,
{
    fmt::from_fn(f)
}

pub fn format_i128<'a>(n: i128, buf: &'a mut NumBuffer<i128>) -> &'a str {
    n.format_into(buf)
}
