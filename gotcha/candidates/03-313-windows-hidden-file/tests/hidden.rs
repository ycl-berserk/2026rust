use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use task::create_hidden;

static COUNTER: AtomicUsize = AtomicUsize::new(0);

fn temp_path() -> PathBuf {
    let mut path = std::env::temp_dir();
    path.push(format!(
        "rbench-hidden-{}-{}",
        std::process::id(),
        COUNTER.fetch_add(1, Ordering::SeqCst)
    ));
    path
}

#[test]
fn creates_hidden_file_with_content() {
    let path = temp_path();
    create_hidden(&path).unwrap();

    let meta = fs::metadata(&path).unwrap();
    assert_ne!(meta.file_attributes() & 0x2, 0);
    assert_eq!(fs::read(&path).unwrap(), b"secret");

    let mut perms = meta.permissions();
    perms.set_readonly(false);
    let _ = fs::set_permissions(&path, perms);
    let _ = fs::remove_file(path);
}
