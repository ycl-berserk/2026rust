pub fn file_prefix(path: &std::path::Path) -> Option<String> {
    let name = path.file_name()?.to_str()?;
    if name.is_empty() {
        return None;
    }

    let bytes = name.as_bytes();
    let end = match bytes.iter().enumerate().skip(1).find(|(_, b)| **b == b'.') {
        Some((i, _)) => i,
        None => name.len(),
    };

    Some(name[..end].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn basic() {
        assert_eq!(file_prefix(Path::new("foo.rs")).as_deref(), Some("foo"));
        assert_eq!(file_prefix(Path::new("foo.tar.gz")).as_deref(), Some("foo"));
        assert_eq!(file_prefix(Path::new("/a/b/foo.tar.gz")).as_deref(), Some("foo"));
    }

    #[test]
    fn leading_dot() {
        assert_eq!(file_prefix(Path::new(".config")).as_deref(), Some(".config"));
        assert_eq!(file_prefix(Path::new(".config.toml")).as_deref(), Some(".config"));
        assert_eq!(file_prefix(Path::new("/x/.hidden.a.b")).as_deref(), Some(".hidden"));
    }

    #[test]
    fn no_dot() {
        assert_eq!(file_prefix(Path::new("README")).as_deref(), Some("README"));
        assert_eq!(file_prefix(Path::new("/usr/bin/sh")).as_deref(), Some("sh"));
    }

    #[test]
    fn none_cases() {
        assert_eq!(file_prefix(Path::new("/")), None);
        assert_eq!(file_prefix(Path::new("..")), None);
        assert_eq!(file_prefix(Path::new(".")), None);
        assert_eq!(file_prefix(Path::new("foo/..")), None);
        assert_eq!(file_prefix(Path::new("")), None);
    }

    #[test]
    fn non_utf8() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let name = OsStr::from_bytes(b"bad\xffname.rs");
        assert_eq!(file_prefix(Path::new(name)), None);
    }
}
