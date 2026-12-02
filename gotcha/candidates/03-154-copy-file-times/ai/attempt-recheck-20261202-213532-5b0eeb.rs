//! Copies a file together with its access and modification timestamps.

use std::fs::{File, FileTimes};
use std::io::{self, copy};
use std::path::Path;

/// Copies the whole content of `source` into `destination` and gives the copy
/// the access and modification times of `source`.
///
/// * `destination` is created if it does not exist and truncated if it does.
/// * The source timestamps are captured before the source content is read, so
///   the observed times cannot be affected by reading the source file.
/// * The returned `u64` is the number of bytes copied.
///
/// The destination is never created or truncated before the source has been
/// successfully opened and its metadata has been read, so a missing source (or
/// any failure while opening/reading it) leaves the destination untouched and
/// reports the original I/O error. A missing parent directory of `destination`
/// likewise surfaces the original I/O error from creating the destination.
///
/// No other attributes of the destination (permissions, owner, creation time)
/// are preserved.
pub fn copy_with_times(source: &Path, destination: &Path) -> io::Result<u64> {
    // 1. Open the source first and snapshot its timestamps before reading any
    //    content, so that consuming the file cannot change what we observe.
    let mut source_file = File::open(source)?;
    let source_meta = source_file.metadata()?;

    let mut times = FileTimes::new();
    times.set_accessed(source_meta.accessed()?);
    times.set_modified(source_meta.modified()?);

    // 2. Only now create (or truncate) the destination.
    let mut destination_file = File::create(destination)?;

    // 3. Copy the complete content.
    let copied = copy(&mut source_file, &mut destination_file)?;

    // 4. Writing the content updates the destination's timestamps, so the
    //    snapshot taken in step 1 is applied afterwards.
    destination_file.set_times(times)?;

    Ok(copied)
}
