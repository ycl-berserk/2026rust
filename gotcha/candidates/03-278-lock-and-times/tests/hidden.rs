use std::fs::{self, File, FileTimes, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use task::copy_with_lock;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_dir() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-lock-times-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    fs::create_dir(&path).unwrap();
    path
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

fn times(path: &Path) -> (SystemTime, SystemTime) {
    let metadata = fs::metadata(path).unwrap();
    (metadata.accessed().unwrap(), metadata.modified().unwrap())
}

#[test]
fn copies_bytes_and_times() {
    let dir = temp_dir();
    let source = dir.join("source");
    let dest = dir.join("dest");
    let data: Vec<u8> = (0..70_000).map(|i| (i % 251) as u8).collect();
    fs::write(&source, &data).unwrap();
    fs::write(&dest, b"old").unwrap();
    stamp(&source);
    let expected = times(&source).1;

    assert_eq!(copy_with_lock(&source, &dest).unwrap(), data.len() as u64);
    assert_eq!(fs::read(&dest).unwrap(), data);
    assert_eq!(times(&dest).1, expected);

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn busy_destination_is_not_truncated() {
    let dir = temp_dir();
    let source = dir.join("source");
    let dest = dir.join("dest");
    fs::write(&source, b"new-data").unwrap();
    fs::write(&dest, b"keep-me").unwrap();

    let blocker = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&dest)
        .unwrap();
    blocker.try_lock().unwrap();

    assert!(copy_with_lock(&source, &dest).is_err());
    blocker.unlock().unwrap();
    assert_eq!(fs::read(&dest).unwrap(), b"keep-me");

    let _ = fs::remove_dir_all(dir);
}

#[test]
fn missing_source_does_not_touch_destination() {
    let dir = temp_dir();
    let source = dir.join("missing");
    let dest = dir.join("dest");
    fs::write(&dest, b"keep-me").unwrap();

    assert!(copy_with_lock(&source, &dest).is_err());
    assert_eq!(fs::read(&dest).unwrap(), b"keep-me");

    let _ = fs::remove_dir_all(dir);
}
