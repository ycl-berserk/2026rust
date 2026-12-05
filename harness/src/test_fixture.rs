#[allow(dead_code)]
mod harness_fixture {
    use std::fs::{self, File, OpenOptions};
    use std::io;
    use std::path::{Component, Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    pub struct Scratch(PathBuf);

    impl Scratch {
        pub fn new() -> io::Result<Self> {
            for _ in 0..128 {
                let name = format!(
                    "harness-fixture-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed)
                );
                let path = std::env::current_dir()?.join(name);
                match fs::create_dir(&path) {
                    Ok(()) => return Ok(Self(path)),
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(error),
                }
            }
            Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "scratch name exhausted",
            ))
        }

        pub fn path(&self) -> &Path {
            &self.0
        }

        pub fn open(&self, name: &str) -> io::Result<File> {
            let mut parts = Path::new(name).components();
            if !matches!(parts.next(), Some(Component::Normal(_))) || parts.next().is_some() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "expected a file name",
                ));
            }
            OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .truncate(false)
                .open(self.0.join(name))
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    pub fn poison_write<T>(lock: &std::sync::RwLock<T>) {
        use std::panic::{catch_unwind, AssertUnwindSafe};
        let _ = catch_unwind(AssertUnwindSafe(|| {
            let _guard = lock.write().unwrap_or_else(|error| error.into_inner());
            panic!("fixture poisons a write lock");
        }));
    }
}
