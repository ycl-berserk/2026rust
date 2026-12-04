use std::fs::{File, FileTimes};
use std::io;
use std::path::Path;

/// 将 `source` 的完整内容复制到 `destination`，并把源文件在读取内容**之前**
/// 取得的最后访问时间与最后修改时间设置到目标文件上。
///
/// 行为约定：
/// - 目标文件不存在则创建，存在则覆盖并截断旧内容。
/// - 打开源文件或读取源元数据失败时，不创建、不截断目标文件。
/// - 源文件或目标父目录不存在时，原样返回对应的 IO 错误。
/// - 复制开始后出错不做回滚。
/// - 成功时返回复制的字节数。
pub fn copy_with_times(source: &Path, destination: &Path) -> io::Result<u64> {
    // 1. 先打开源文件，并在读取任何内容之前取得其时间戳。
    //    此阶段的任何失败都不会影响目标文件。
    let mut src = File::open(source)?;
    let metadata = src.metadata()?;
    let accessed = metadata.accessed()?;
    let modified = metadata.modified()?;

    // 2. 源文件已打开且元数据已取得，现在才创建/截断目标文件。
    let mut dst = File::create(destination)?;

    // 3. 复制全部内容（自动循环直到 EOF）。
    let copied = io::copy(&mut src, &mut dst)?;

    // 4. 所有写入结束后再设置时间戳，避免写操作刷新修改时间。
    //    时间精度由文件系统决定。
    let times = FileTimes::new().set_accessed(accessed).set_modified(modified);
    dst.set_times(times)?;

    Ok(copied)
}
