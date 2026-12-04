//! 复制文件内容，并把源文件的访问时间 / 修改时间带到目标文件上。
#![forbid(unsafe_code)]

use std::fs::{File, FileTimes, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

/// 把 `source` 的完整内容复制到 `destination`，并把目标的最后访问时间与
/// 最后修改时间设为源文件在读取内容之前的时间戳。
///
/// * 目标不存在时创建；存在时覆盖并截断。
/// * 打开源文件或读取源元数据失败时，不会创建或截断目标文件。
/// * 成功时返回实际复制的字节数。
pub fn copy_with_times(source: &Path, destination: &Path) -> io::Result<u64> {
    // 1. 先打开源文件并取得时间戳。此时尚未读取任何内容，
    //    因此源文件的访问时间不会被读取操作影响。
    let mut src = File::open(source)?;
    let src_meta = src.metadata()?;
    let accessed = src_meta.accessed()?;
    let modified = src_meta.modified()?;

    // 2. 源文件与元数据都准备好了，才创建 / 截断目标文件。
    let mut dst = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(destination)?;

    // 3. 复制内容（目标旧内容已被截断，返回值即复制的字节数）。
    let copied = io::copy(&mut src, &mut dst)?;
    dst.flush()?;

    // 4. 最后恢复时间戳。
    let times = FileTimes::new().set_accessed(accessed).set_modified(modified);
    dst.set_times(times)?;

    Ok(copied)
}
