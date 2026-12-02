pub fn path_equals<P>(path: P, text: &str) -> bool
where
    P: std::cmp::PartialEq<str>,
{
    std::cmp::PartialEq::<str>::eq(&path, text)
}

pub fn cstring_equals<C>(cstring: C, cstr: &std::ffi::CStr) -> bool
where
    C: std::cmp::PartialEq<std::ffi::CStr>,
{
    std::cmp::PartialEq::<std::ffi::CStr>::eq(&cstring, cstr)
}
