//! 1.91 的 `Path: PartialEq<str>` 和 1.90 的 `CString: PartialEq<CStr>`。

use std::ffi::CStr;

pub fn path_equals<P>(path: P, text: &str) -> bool
where
    P: PartialEq<str>,
{
    path == *text
}

pub fn cstring_equals<C>(cstring: C, cstr: &CStr) -> bool
where
    C: PartialEq<CStr>,
{
    cstring == *cstr
}
