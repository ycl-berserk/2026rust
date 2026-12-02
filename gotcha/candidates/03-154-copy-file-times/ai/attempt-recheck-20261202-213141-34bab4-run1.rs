//! 复制文件内容，并保留源文件的访问时间与修改时间。
//!
//! 与 [`std::fs::copy`] 相比，本实现还会把目标文件的**最后访问时间**设置为
//! 源文件的访问时间，并保证在成功读取到源文件元数据之前不会创建或截断目标文件。

use std::fs::{File, FileTimes, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

/// 把 `source` 的完整内容复制到 `destination`，返回复制的字节数。
///
/// 目标文件不存在时创建，已存在时覆盖并截断。目标的最后访问时间与最后修改
/// 时间被设置为“读取源文件内容之前”取得的源文件时间戳，比较精度由文件系统
/// 决定。目标的权限、所有者和创建时间不作保证。
///
/// # 错误
///
/// 打开源文件或读取源元数据失败时返回原始 IO 错误，且**不会**创建或截断目标
/// 文件；目标父目录不存在等情况同样原样返回 IO 错误。复制开始之后发生错误不做
/// 回滚。
pub fn copy_with_times(source: &Path, destination: &Path) -> io::Result<u64> {
    // 1. 先打开源文件并读取其元数据（含时间戳）。
    //    这里任何失败都不会触碰目标文件。
    let mut source_file = File::open(source)?;
    let metadata = source_file.metadata()?;
    let mut times = FileTimes::new();
    times
        .set_accessed(metadata.accessed()?)
        .set_modified(metadata.modified()?);

    // 2. 确认源文件可用后，才创建/截断目标文件。
    let mut destination_file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(destination)?;

    // 3. 复制完整内容（写入直接进入系统调用，不经过缓冲层）。
    let copied = io::copy(&mut source_file, &mut destination_file)?;
    destination_file.flush()?;

    // 4. 复制写入会改动目标的 mtime，因此最后再回填源文件的时间戳。
    destination_file.set_times(times)?;

    Ok(copied)
}
