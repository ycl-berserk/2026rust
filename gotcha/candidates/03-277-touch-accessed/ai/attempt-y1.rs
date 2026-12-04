use std::fs::{File, FileTimes};
use std::io;
use std::path::Path;
use std::time::SystemTime;

pub fn touch_accessed(path: &Path, accessed: SystemTime) -> io::Result<()> {
    // 优先用可写方式打开（Windows 的 set_times 需要写属性权限）；
    // 若失败则退回只读打开（Unix 上只读文件、目录也能设置时间）。
    // 两种方式都只是打开，不读写数据，故不会改动任何元数据。
    let file = match File::options().write(true).open(path) {
        Ok(file) => file,
        Err(write_err) => File::open(path).map_err(|_| write_err)?,
    };

    // 只设置访问时间：未指定的修改时间保持原值不变，
    // 长度、权限等其它元数据不受影响。
    file.set_times(FileTimes::new().set_accessed(accessed))
}
