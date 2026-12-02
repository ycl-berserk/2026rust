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

mod char_tests {
    use task::{ceil_boundary, floor_boundary, safe_prefix};

    const F: usize = floor_boundary("é", 1);
    const C: usize = ceil_boundary("é", 1);

    #[test]
    fn const_context() {
        assert_eq!(F, 0);
        assert_eq!(C, 2);
    }

    #[test]
    fn unicode_boundaries() {
        let s = "a€🧪z";
        for i in 0..=s.len() {
            let f = floor_boundary(s, i);
            let c = ceil_boundary(s, i);
            assert!(s.is_char_boundary(f));
            assert!(s.is_char_boundary(c));
            assert!(f <= i.min(s.len()));
            assert!(c >= i.min(s.len()));
        }
    }

    #[test]
    fn safe_prefix_values() {
        assert_eq!(safe_prefix("éx", 1), "");
        assert_eq!(safe_prefix("éx", 2), "é");
        assert_eq!(safe_prefix("éx", 99), "éx");
    }
}
