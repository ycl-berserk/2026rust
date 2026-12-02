//! Copy a file's full contents while preserving its access and modification
//! times.

use std::fs::{File, FileTimes};
use std::io;
use std::path::Path;

/// Copies the whole content of `source` into `destination`, creating the
/// destination if it does not exist and truncating it otherwise.
///
/// The destination's last access time and last modification time are set to
/// the source's timestamps as they were captured *before* any of the source's
/// content was read (reading may update the source's access time).
///
/// The number of bytes copied is returned. If opening the source or reading
/// its metadata fails, the destination is not created or truncated.
pub fn copy_with_times(source: &Path, destination: &Path) -> io::Result<u64> {
    // Open the source first: if this fails, nothing must have been created or
    // truncated at the destination yet.
    let mut source_file = File::open(source)?;

    // Capture the source timestamps before a single byte of content is read,
    // so that they are not affected by the reads performed below.
    let metadata = source_file.metadata()?;
    let accessed = metadata.accessed()?;
    let modified = metadata.modified()?;

    // Only now create / truncate the destination.
    let mut destination_file = File::create(destination)?;

    let bytes_copied = io::copy(&mut source_file, &mut destination_file)?;

    // Writing to the destination updates its timestamps, so restore the
    // captured ones afterwards.
    let mut times = FileTimes::new();
    times.set_accessed(accessed);
    times.set_modified(modified);
    destination_file.set_times(times)?;

    Ok(bytes_copied)
}
