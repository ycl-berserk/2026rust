use std::fs::{self, File, FileTimes};
use std::io;
use std::path::Path;

pub fn copy_with_times(source: &Path, destination: &Path) -> io::Result<u64> {
    let metadata = fs::metadata(source)?;
    let times = FileTimes::new()
        .set_accessed(metadata.accessed()?)
        .set_modified(metadata.modified()?);
    let mut input = File::open(source)?;
    let mut output = File::create(destination)?;
    let copied = io::copy(&mut input, &mut output)?;
    output.set_times(times)?;
    Ok(copied)
}
