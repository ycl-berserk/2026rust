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

mod carry_tests {
    use task::{add_with_carry, mul_with_carry, sub_with_borrow};

    #[test]
    fn add_carry() {
        assert_eq!(add_with_carry(1, 2, false), (3, false));
        assert_eq!(add_with_carry(u32::MAX, 0, true), (0, true));
        assert_eq!(add_with_carry(u32::MAX, 1, false), (0, true));
    }

    #[test]
    fn sub_borrow() {
        assert_eq!(sub_with_borrow(3, 2, true), (0, false));
        assert_eq!(sub_with_borrow(0, 0, true), (u32::MAX, true));
    }

    #[test]
    fn mul_carry() {
        assert_eq!(mul_with_carry(5, 2, 10), (20, 0));
        assert_eq!(mul_with_carry(1_000_000_000, 10, 0), (1_410_065_408, 2));
        assert_eq!(mul_with_carry(u32::MAX, u32::MAX, u32::MAX), (0, u32::MAX));
    }
}
