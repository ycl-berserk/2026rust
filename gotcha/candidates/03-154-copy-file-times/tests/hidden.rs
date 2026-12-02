use std::fs::{self, File, FileTimes};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use task::copy_with_times;

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let sequence = NEXT.fetch_add(1, Ordering::Relaxed);
        let path =
            std::env::temp_dir().join(format!("task-copy-times-{}-{sequence}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        for name in ["source", "destination", "empty", "old", "existing"] {
            let _ = fs::remove_file(self.join(name));
        }
        let _ = fs::remove_dir(&self.0);
    }
}

fn times(path: &Path) -> (SystemTime, SystemTime) {
    let metadata = fs::metadata(path).unwrap();
    (metadata.accessed().unwrap(), metadata.modified().unwrap())
}

fn stamp(path: &Path) {
    File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_times(
            FileTimes::new()
                .set_accessed(UNIX_EPOCH + Duration::from_secs(1_000_000_000))
                .set_modified(UNIX_EPOCH + Duration::from_secs(1_100_000_000)),
        )
        .unwrap();
}

#[test]
fn copies_binary_data_and_both_timestamps() {
    let dir = TempDir::new();
    let source = dir.join("source");
    let destination = dir.join("destination");
    let data: Vec<u8> = (0..131_085).map(|i| (i % 256) as u8).collect();
    fs::write(&source, &data).unwrap();
    stamp(&source);
    let expected = times(&source);
    assert_ne!(expected.0, expected.1);
    assert_eq!(
        copy_with_times(&source, &destination).unwrap(),
        data.len() as u64
    );
    assert_eq!(times(&destination), expected);
    assert_eq!(fs::read(destination).unwrap(), data);
}

#[test]
fn truncates_existing_destination_even_for_empty_source() {
    let dir = TempDir::new();
    let source = dir.join("empty");
    let destination = dir.join("old");
    fs::write(&source, b"").unwrap();
    fs::write(&destination, b"old contents").unwrap();
    stamp(&source);
    let expected = times(&source);
    assert_eq!(copy_with_times(&source, &destination).unwrap(), 0);
    assert_eq!(times(&destination), expected);
    assert_eq!(fs::metadata(destination).unwrap().len(), 0);
}

#[test]
fn source_error_does_not_touch_destination() {
    let dir = TempDir::new();
    let destination = dir.join("existing");
    fs::write(&destination, b"retain").unwrap();
    let error = copy_with_times(&dir.join("missing"), &destination).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
    assert_eq!(fs::read(destination).unwrap(), b"retain");
    let absent = dir.join("absent");
    assert!(copy_with_times(&dir.join("missing"), &absent).is_err());
    assert!(!absent.exists());
}

#[test]
fn returns_destination_error() {
    let dir = TempDir::new();
    let source = dir.join("existing");
    fs::write(&source, b"data").unwrap();
    let error = copy_with_times(&source, &dir.join("missing/target")).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
}
