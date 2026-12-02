use std::fs::{File, FileTimes};
use std::io;
use std::path::Path;

/// Copies the whole content of `source` into `destination`.
///
/// The destination is created if it does not exist yet and truncated if it
/// does; the number of bytes written is returned.
///
/// The destination's last access time and last modification time are set to the
/// times the source had *before* its content was read (reading the source may
/// update its access time, so the values are snapshotted up front).
///
/// If opening the source or reading its metadata fails, the destination is
/// never created or truncated. Once the copy has started, a failure may leave a
/// partially written destination behind; no rollback is attempted.
pub fn copy_with_times(source: &Path, destination: &Path) -> io::Result<u64> {
    // 1. Open the source and snapshot its timestamps before any read happens.
    //    Nothing has been created or truncated yet, so a failure here simply
    //    propagates and leaves the destination untouched.
    let mut src = File::open(source)?;
    let metadata = src.metadata()?;
    let accessed = metadata.accessed()?;
    let modified = metadata.modified()?;

    // 2. Only now create (or truncate) the destination.
    let mut dst = File::create(destination)?;

    // 3. Copy the content. `File` writes are unbuffered, so when this returns
    //    every byte has reached the file system, which has meanwhile stamped
    //    the destination with "now"; those stamps are overwritten below.
    let written = io::copy(&mut src, &mut dst)?;

    // 4. Apply the source's timestamps to the destination.
    let mut times = FileTimes::new();
    times.set_accessed(accessed);
    times.set_modified(modified);
    dst.set_times(times)?;

    Ok(written)
}
