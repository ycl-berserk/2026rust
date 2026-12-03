use std::ffi::{OsStr, OsString};

pub fn leak_os(value: OsString) -> &'static mut OsStr {
    value.leak()
}
