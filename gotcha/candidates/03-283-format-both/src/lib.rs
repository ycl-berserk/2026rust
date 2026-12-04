use core::fmt::NumBuffer;

pub fn format_signed<'a>(n: i128, buf: &'a mut NumBuffer<i128>) -> &'a str {
    n.format_into(buf)
}

pub fn format_unsigned<'a>(n: u128, buf: &'a mut NumBuffer<u128>) -> &'a str {
    n.format_into(buf)
}
