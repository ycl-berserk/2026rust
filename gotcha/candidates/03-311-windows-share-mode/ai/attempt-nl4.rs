#[cfg(windows)]
pub fn open_exclusive(path: &std::path::Path) -> std::io::Result<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;

    // 0 == FILE_SHARE_NONE：不允许任何其它句柄与本句柄共享此文件
    const SHARE_NONE: u32 = 0;

    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(SHARE_NONE)
        .open(path)
}
