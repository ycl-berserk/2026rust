//! Copy a file's contents while preserving its last access and modification times.

use std::fs::{File, FileTimes, OpenOptions};
use std::io;
use std::path::Path;

/// Copies the whole content of `source` into `destination` and gives the
/// destination the source's last access and last modification times.
///
/// * The source is opened and its timestamps are captured before any content is
///   read (reading may update the source's access time).
/// * The destination is only created/truncated after the source has been opened
///   and its metadata read successfully.
/// * The destination is created when missing and truncated when it already
///   exists, so old content is replaced.
/// * Returns the number of bytes copied.
///
/// On failure the original I/O error is returned; if the copy has already
/// started, the destination may be partially written.
pub fn copy_with_times(source: &Path, destination: &Path) -> io::Result<u64> {
    // 1. Open the source first: nothing may touch the destination when the
    //    source cannot be opened or its metadata cannot be read.
    let mut src = File::open(source)?;

    // 2. Capture the timestamps before reading any content.
    let metadata = src.metadata()?;
    let accessed = metadata.accessed()?;
    let modified = metadata.modified()?;
    let times = FileTimes::new().set_accessed(accessed).set_modified(modified);

    // 3. Create the destination (truncating it if it already exists).
    let mut dst = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(destination)?;

    // 4. Copy the complete content.
    let copied = io::copy(&mut src, &mut dst)?;

    // 5. Restore the source timestamps once all writes are done, so nothing can
    //    bump them afterwards.
    dst.set_times(times)?;

    Ok(copied)
}
