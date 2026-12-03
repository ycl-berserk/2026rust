pub fn leak_os(value: std::ffi::OsString) -> &'static mut std::ffi::OsStr {
    let leaked: &'static mut std::ffi::OsString = Box::leak(Box::new(value));
    std::ops::DerefMut::deref_mut(leaked)
}
