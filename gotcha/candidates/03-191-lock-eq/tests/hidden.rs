mod lock_tests {
    use std::fs::OpenOptions;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use task::{lock_exclusive, try_lock_exclusive, unlock};

    static COUNTER: AtomicUsize = AtomicUsize::new(0);

    fn temp_path() -> PathBuf {
        let mut path = std::env::temp_dir();
        path.push(format!(
            "rbench-combo-lock-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::write(&path, b"x").unwrap();
        path
    }

    fn open(path: &PathBuf) -> std::fs::File {
        OpenOptions::new().read(true).write(true).open(path).unwrap()
    }

    #[test]
    fn busy_returns_false() {
        let path = temp_path();
        let first = open(&path);
        let second = open(&path);
        assert_eq!(try_lock_exclusive(&first).unwrap(), true);
        assert_eq!(try_lock_exclusive(&second).unwrap(), false);
        unlock(&first).unwrap();
        assert_eq!(try_lock_exclusive(&second).unwrap(), true);
        unlock(&second).unwrap();
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn blocking_lock_works() {
        let path = temp_path();
        let file = open(&path);
        lock_exclusive(&file).unwrap();
        unlock(&file).unwrap();
        let _ = std::fs::remove_file(path);
    }
}

mod eq_tests {
    use std::ffi::{CStr, CString};
    use std::path::PathBuf;
    use task::{cstring_equals, path_equals};

    #[test]
    fn path_equals_str() {
        assert!(path_equals(PathBuf::from("a/b"), "a/b"));
        assert!(!path_equals(PathBuf::from("a/b"), "a/c"));
    }

    #[test]
    fn cstring_equals_cstr() {
        let cstring = CString::new("hello").unwrap();
        let cstr = CStr::from_bytes_with_nul(b"hello\0").unwrap();
        assert!(cstring_equals(cstring, cstr));
    }
}
