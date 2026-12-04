use std::fs::{FileTimes, OpenOptions};
use std::path::Path;
use std::time::SystemTime;

pub fn touch_accessed(path: &Path, accessed: SystemTime) -> std::io::Result<()> {
    let file = OpenOptions::new().write(true).open(path)?;
    file.set_times(FileTimes::new().set_accessed(accessed))
}
