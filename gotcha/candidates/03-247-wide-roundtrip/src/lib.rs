#![cfg(windows)]

use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};

pub fn roundtrip_wide(data: &[u16]) -> Vec<u16> {
    let os = OsString::from_wide(data);
    os.encode_wide().collect()
}
