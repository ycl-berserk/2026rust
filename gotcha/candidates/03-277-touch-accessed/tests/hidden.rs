use std::fs::{self, File, FileTimes};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use task::touch_accessed;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-touch-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    fs::write(&path, b"hello").unwrap();
    path
}

fn stamp(path: &PathBuf) {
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
fn only_accessed_changes() {
    let path = temp_path();
    stamp(&path);
    let before = fs::metadata(&path).unwrap();
    let modified_before = before.modified().unwrap();
    let accessed_before = before.accessed().unwrap();

    let target = UNIX_EPOCH + Duration::from_secs(1_234_567_890);
    touch_accessed(&path, target).unwrap();

    let after = fs::metadata(&path).unwrap();
    assert_eq!(after.accessed().unwrap(), target);
    assert_eq!(after.modified().unwrap(), modified_before);
    assert_ne!(after.accessed().unwrap(), accessed_before);

    let _ = fs::remove_file(path);
}
