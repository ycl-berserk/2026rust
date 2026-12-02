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

mod sub_tests {
    use task::{checked_signed_diff_u64, checked_sub_u64};

    const C: Option<u64> = checked_sub_u64(1, -2);
    const D: Option<i64> = checked_signed_diff_u64(10, 2);

    #[test]
    fn const_context() {
        assert_eq!(C, Some(3));
        assert_eq!(D, Some(8));
    }

    #[test]
    fn checked_sub() {
        assert_eq!(checked_sub_u64(1, 2), None);
        assert_eq!(checked_sub_u64(0, i64::MIN), Some(9_223_372_036_854_775_808));
        assert_eq!(checked_sub_u64(u64::MAX, -1), None);
    }

    #[test]
    fn signed_diff() {
        assert_eq!(checked_signed_diff_u64(2, 10), Some(-8));
        assert_eq!(checked_signed_diff_u64(u64::MAX, u64::MAX), Some(0));
        assert_eq!(checked_signed_diff_u64(u64::MAX, 0), None);
        assert_eq!(
            checked_signed_diff_u64(i64::MAX as u64, u64::MAX),
            Some(i64::MIN)
        );
    }
}
