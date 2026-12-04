use std::fs::{self, File, FileTimes, OpenOptions};
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use task::{busy_len, exclusive_flag, touch_modified};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-times-lock-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    std::fs::write(&path, b"hello").unwrap();
    path
}

fn open(path: &PathBuf) -> std::fs::File {
    OpenOptions::new().read(true).write(true).open(path).unwrap()
}

#[test]
fn modifies_only_modified_and_lock_states() {
    let path = temp_path();
    let file = File::options().write(true).open(&path).unwrap();
    file.set_times(
        FileTimes::new()
            .set_accessed(UNIX_EPOCH + Duration::from_secs(1_000_000_000))
            .set_modified(UNIX_EPOCH + Duration::from_secs(1_100_000_000)),
    )
    .unwrap();
    drop(file);

    let target = UNIX_EPOCH + Duration::from_secs(1_234_567_890);
    touch_modified(&path, target).unwrap();
    let meta = fs::metadata(&path).unwrap();
    assert_eq!(meta.modified().unwrap(), target);
    assert_eq!(meta.len(), 5);

    let a = open(&path);
    let b = open(&path);
    assert_eq!(exclusive_flag(&a).unwrap(), true);
    assert_eq!(busy_len(&a).unwrap(), (false, 5));

    a.try_lock().unwrap();
    assert_eq!(exclusive_flag(&b).unwrap(), false);
    assert_eq!(busy_len(&b).unwrap(), (true, 0));
    a.unlock().unwrap();

    assert_eq!(exclusive_flag(&b).unwrap(), true);
    assert_eq!(busy_len(&b).unwrap(), (false, 5));

    let _ = fs::remove_file(path);
}
